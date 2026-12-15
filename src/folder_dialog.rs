//! The Windows shell picker runs in a short-lived invocation of our own EXE.
//! A private pipe gates startup until the child belongs to a kill-on-close job.
use slint::winit_030::winit::raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawWindowHandle,
    Win32WindowHandle, WindowHandle,
};
use std::{
    io::{Read, Write},
    num::NonZeroIsize,
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        io::AsRawHandle,
        process::CommandExt,
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread::{self, JoinHandle},
};
use windows::{
    core::PCWSTR,
    Win32::{
        Foundation::{CloseHandle, HANDLE, HWND},
        System::{
            JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
                SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
                JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            },
            Threading::CREATE_NO_WINDOW,
        },
        UI::{
            Input::KeyboardAndMouse::{EnableWindow, IsWindowEnabled},
            WindowsAndMessaging::GetWindowThreadProcessId,
        },
    },
};

const MODE: &str = "--xar-folder-dialog";
const MAX_PATH_BYTES: usize = 65534;
type Selection = Result<Option<PathBuf>, String>;

fn hwnd(owner: NonZeroIsize) -> HWND {
    HWND(owner.get() as *mut std::ffi::c_void)
}

fn belongs_to(owner: NonZeroIsize, pid: u32) -> bool {
    let mut actual = 0;
    unsafe { GetWindowThreadProcessId(hwnd(owner), Some(&mut actual)) != 0 && actual == pid }
}

struct Owner(NonZeroIsize);
impl HasWindowHandle for Owner {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        // The parent process keeps its native window alive until the request ends.
        Ok(unsafe {
            WindowHandle::borrow_raw(RawWindowHandle::Win32(Win32WindowHandle::new(self.0)))
        })
    }
}
impl HasDisplayHandle for Owner {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(DisplayHandle::windows())
    }
}

fn encode(path: &Path) -> Vec<u8> {
    path.as_os_str()
        .encode_wide()
        .flat_map(u16::to_le_bytes)
        .collect()
}
fn decode(bytes: &[u8]) -> Selection {
    if bytes.is_empty() {
        return Ok(None);
    }
    if bytes.len() > MAX_PATH_BYTES || !bytes.len().is_multiple_of(2) {
        return Err("Invalid folder dialog response".into());
    }
    let (pairs, _) = bytes.as_chunks::<2>();
    let wide: Vec<u16> = pairs.iter().copied().map(u16::from_le_bytes).collect();
    if wide.contains(&0) {
        return Err("Invalid folder dialog path".into());
    }
    let path = PathBuf::from(std::ffi::OsString::from_wide(&wide));
    if !path.is_absolute() {
        return Err("Folder dialog returned a relative path".into());
    }
    Ok(Some(path))
}

/// Called before single-instance handling, settings, updater acknowledgement or Slint startup.
pub fn helper_mode() {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new(MODE)) {
        return;
    }
    let result = (|| -> Result<(), String> {
        let owner = args
            .next()
            .and_then(|v| v.to_str()?.parse::<isize>().ok())
            .and_then(NonZeroIsize::new)
            .ok_or("Missing dialog owner")?;
        let pid = args
            .next()
            .and_then(|v| v.to_str()?.parse::<u32>().ok())
            .ok_or("Missing dialog owner process")?;
        if args.next().is_some() {
            return Err("Unexpected dialog arguments".into());
        }
        let mut gate = [0u8];
        std::io::stdin()
            .read_exact(&mut gate)
            .map_err(|e| e.to_string())?;
        if gate != [1] || !belongs_to(owner, pid) {
            return Err("Invalid dialog owner".into());
        }
        // Keep exactly the same rfd Windows picker, but never initialize it in the parent.
        if let Some(path) = rfd::FileDialog::new()
            .set_parent(&Owner(owner))
            .pick_folder()
        {
            let bytes = encode(&path);
            if bytes.len() > MAX_PATH_BYTES || bytes.is_empty() {
                return Err("Invalid folder path length".into());
            }
            let mut out = std::io::stdout().lock();
            out.write_all(&bytes)
                .and_then(|_| out.flush())
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    })();
    std::process::exit(if result.is_ok() { 0 } else { 1 });
}

struct Job(HANDLE);
impl Job {
    fn new() -> Result<Self, String> {
        unsafe {
            let job = Self(CreateJobObjectW(None, PCWSTR::null()).map_err(|e| e.to_string())?);
            let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                std::mem::size_of_val(&info) as u32,
            )
            .map_err(|e| e.to_string())?;
            Ok(job)
        }
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

/// Owned by the UI controller only while the dialog is pending.
pub struct Request {
    job: Option<Job>,
    waiter: Option<JoinHandle<()>>,
    owner: NonZeroIsize,
}
impl Request {
    pub fn start(
        owner: NonZeroIsize,
        english: bool,
        complete: impl FnOnce(Selection) + Send + 'static,
    ) -> Result<Self, String> {
        let pid = std::process::id();
        if !belongs_to(owner, pid) || !unsafe { IsWindowEnabled(hwnd(owner)).as_bool() } {
            return Err("Folder dialog owner unavailable".into());
        }
        let job = Job::new()?;
        let mut child = Command::new(std::env::current_exe().map_err(|e| e.to_string())?)
            .arg(MODE)
            .arg(owner.get().to_string())
            .arg(pid.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW.0)
            .spawn()
            .map_err(|e| e.to_string())?;
        if let Err(e) = unsafe { AssignProcessToJobObject(job.0, HANDLE(child.as_raw_handle())) } {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e.to_string());
        }
        let mut gate = child
            .stdin
            .take()
            .ok_or("Missing folder dialog startup pipe")?;
        let waiter = thread::Builder::new()
            .name("xar-folder-wait".into())
            .spawn(move || {
                // wait_with_output drains stdout while waiting, including long UTF-16 paths.
                let result = child
                    .wait_with_output()
                    .map_err(|e| e.to_string())
                    .and_then(|out| {
                        if !out.status.success() {
                            let message = if english {
                                "Folder dialog ended unexpectedly"
                            } else {
                                "Ordnerdialog unerwartet beendet"
                            };
                            return Err(match out.status.code() {
                                Some(code) => format!("{message} (0x{:08x})", code as u32),
                                None => message.to_owned(),
                            });
                        }
                        decode(&out.stdout)
                    });
                complete(result);
            })
            .map_err(|e| e.to_string())?;
        let request = Self {
            job: Some(job),
            waiter: Some(waiter),
            owner,
        };
        // If this fails, Request::drop kills the child and joins the waiter.
        gate.write_all(&[1]).map_err(|e| e.to_string())?;
        drop(gate);
        Ok(request)
    }
}
impl Drop for Request {
    fn drop(&mut self) {
        // Closing the job also handles exit/update while the dialog is open.
        // On normal completion the child has already exited.
        drop(self.job.take());
        if let Some(waiter) = self.waiter.take() {
            let _ = waiter.join();
        }
        // A killed/crashed native picker may not have restored its modal owner.
        if belongs_to(self.owner, std::process::id())
            && !unsafe { IsWindowEnabled(hwnd(self.owner)).as_bool() }
        {
            unsafe {
                let _ = EnableWindow(hwnd(self.owner), true);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn job_fixture() {
        // This fixture is inert in the ordinary test run.
        if std::env::var_os("XAR_TEST_FOLDER_JOB").is_some() {
            let mut gate = [0u8];
            if std::io::stdin().read_exact(&mut gate).is_ok() {
                thread::sleep(std::time::Duration::from_secs(30));
            }
        }
    }

    #[test]
    fn closing_job_terminates_only_its_child() {
        use std::time::{Duration, Instant};
        for _ in 0..5 {
            let job = Job::new().unwrap();
            let mut child = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "folder_dialog::tests::job_fixture",
                    "--nocapture",
                ])
                .env("XAR_TEST_FOLDER_JOB", "1")
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .creation_flags(CREATE_NO_WINDOW.0)
                .spawn()
                .unwrap();
            if let Err(e) =
                unsafe { AssignProcessToJobObject(job.0, HANDLE(child.as_raw_handle())) }
            {
                let _ = child.kill();
                let _ = child.wait();
                panic!("Could not assign test child to job: {e}");
            }
            let mut gate = child.stdin.take().unwrap();
            gate.write_all(&[1]).unwrap();
            drop(gate);
            // The child has a 30s lifetime; job closure must stop it promptly.
            drop(job);
            let deadline = Instant::now() + Duration::from_secs(5);
            loop {
                if child.try_wait().unwrap().is_some() {
                    break;
                }
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("Job child survived closure");
                }
                thread::sleep(Duration::from_millis(20));
            }
        }
    }

    #[test]
    fn response_preserves_unicode_and_cancel() {
        let path = PathBuf::from(r"C:\Bilder\Grüße 🌅");
        assert_eq!(decode(&encode(&path)).unwrap(), Some(path));
        assert_eq!(decode(&[]).unwrap(), None);
    }
    #[test]
    fn response_rejects_malformed_or_relative_paths() {
        assert!(decode(&[1]).is_err());
        assert!(decode(&[0, 0]).is_err());
        assert!(decode(&vec![1; MAX_PATH_BYTES + 2]).is_err());
        assert!(decode(&encode(Path::new("relative"))).is_err());
    }
}
