//! Native Windows tray, single-instance guard and explicit startup shortcut.
use std::{
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    sync::{mpsc, Arc},
};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};
use windows::{
    core::{w, Interface, PCWSTR},
    Win32::{
        Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, WAIT_OBJECT_0},
        System::{
            Com::{
                CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile,
                CLSCTX_ALL, COINIT_APARTMENTTHREADED, STGM_READ,
            },
            Threading::{
                CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForMultipleObjects,
                EVENT_MODIFY_STATE, INFINITE,
            },
        },
        UI::{
            Shell::{
                FOLDERID_Startup, IShellLinkW, SHGetKnownFolderPath, ShellLink, KNOWN_FOLDER_FLAG,
            },
            WindowsAndMessaging::{
                FindWindowW, MessageBoxW, SetForegroundWindow, ShowWindow, MB_ICONERROR, MB_OK,
                SW_RESTORE,
            },
        },
    },
};
pub struct Instance {
    mutex: HANDLE,
    open: HANDLE,
    stop: HANDLE,
    waiter: Option<std::thread::JoinHandle<()>>,
}
impl Instance {
    pub fn acquire() -> Result<Option<Self>, String> {
        unsafe {
            let handle = CreateMutexW(None, false, w!("Local\\RendoXar.WallpaperXar"))
                .map_err(|e| e.to_string())?;
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = CloseHandle(handle);
                // New instances notify the existing Slint event loop. Fall back to the
                // previous native window activation when 0.5.x owns the mutex.
                if let Ok(event) = OpenEventW(
                    EVENT_MODIFY_STATE,
                    false,
                    w!("Local\\RendoXar.WallpaperXar.Open"),
                ) {
                    let _ = SetEvent(event);
                    let _ = CloseHandle(event);
                } else if let Ok(hwnd) = FindWindowW(None, w!("WallpaperXar")) {
                    let _ = ShowWindow(hwnd, SW_RESTORE);
                    let _ = SetForegroundWindow(hwnd);
                }
                return Ok(None);
            }
            let open =
                match CreateEventW(None, false, false, w!("Local\\RendoXar.WallpaperXar.Open")) {
                    Ok(h) => h,
                    Err(e) => {
                        let _ = CloseHandle(handle);
                        return Err(e.to_string());
                    }
                };
            let stop = match CreateEventW(None, true, false, PCWSTR::null()) {
                Ok(h) => h,
                Err(e) => {
                    let _ = CloseHandle(open);
                    let _ = CloseHandle(handle);
                    return Err(e.to_string());
                }
            };
            Ok(Some(Self {
                mutex: handle,
                open,
                stop,
                waiter: None,
            }))
        }
    }
    pub fn listen(&mut self) -> Result<(), std::io::Error> {
        // Handles are owned by Instance until the thread has joined.
        let (stop, open) = (self.stop.0 as usize, self.open.0 as usize);
        self.waiter = Some(
            std::thread::Builder::new()
                .name("single-instance".into())
                .spawn(move || {
                    let handles = [
                        HANDLE(stop as *mut std::ffi::c_void),
                        HANDLE(open as *mut std::ffi::c_void),
                    ];
                    loop {
                        let result = unsafe { WaitForMultipleObjects(&handles, false, INFINITE) };
                        if result.0 != WAIT_OBJECT_0.0 + 1 {
                            break;
                        }
                        crate::app::wake_open();
                    }
                })?,
        );
        Ok(())
    }
}
impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            let _ = SetEvent(self.stop);
        }
        if let Some(waiter) = self.waiter.take() {
            let _ = waiter.join();
        }
        unsafe {
            let _ = CloseHandle(self.stop);
            let _ = CloseHandle(self.open);
            let _ = CloseHandle(self.mutex);
        }
    }
}
pub fn show_error(message: &str) {
    let text: Vec<u16> = message.encode_utf16().chain([0]).collect();
    unsafe {
        let _ = MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            w!("WallpaperXar"),
            MB_OK | MB_ICONERROR,
        );
    }
}
struct Apartment;
impl Apartment {
    fn new() -> Result<Self, String> {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED)
                .ok()
                .map_err(|e| e.to_string())?;
        }
        Ok(Self)
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}
fn wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}
const MARKER: &str = "RendoXar WallpaperXar startup shortcut";
fn startup_path() -> Result<PathBuf, String> {
    unsafe {
        let ptr = SHGetKnownFolderPath(&FOLDERID_Startup, KNOWN_FOLDER_FLAG(0), None)
            .map_err(|e| e.to_string())?;
        let path = PathBuf::from(std::ffi::OsString::from_wide(ptr.as_wide()));
        CoTaskMemFree(Some(ptr.0.cast()));
        Ok(path.join("RendoXar WallpaperXar.lnk"))
    }
}
fn owned_link(path: &Path) -> Result<bool, String> {
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.to_string()),
        Ok(meta) => {
            if !meta.is_file() || meta.file_type().is_symlink() {
                return Err("Startup path is not a regular shortcut".into());
            }
            let _apartment = Apartment::new()?;
            unsafe {
                let link: IShellLinkW =
                    CoCreateInstance(&ShellLink, None, CLSCTX_ALL).map_err(|e| e.to_string())?;
                let persist: IPersistFile = link.cast().map_err(|e| e.to_string())?;
                let name = wide(path);
                persist
                    .Load(PCWSTR(name.as_ptr()), STGM_READ)
                    .map_err(|e| e.to_string())?;
                let mut description = [0u16; 256];
                link.GetDescription(&mut description)
                    .map_err(|e| e.to_string())?;
                let end = description
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(description.len());
                if String::from_utf16_lossy(&description[..end]) != MARKER {
                    return Err("Unrelated startup shortcut; left unchanged".into());
                }
            }
            Ok(true)
        }
    }
}
pub fn startup_enabled() -> Result<bool, String> {
    owned_link(&startup_path()?)
}
pub fn set_startup(enable: bool) -> Result<(), String> {
    let path = startup_path()?;
    let exists = owned_link(&path)?;
    if !enable {
        if exists {
            std::fs::remove_file(path).map_err(|e| e.to_string())?;
        }
        return Ok(());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let target = wide(&exe);
    let name = wide(&path);
    let marker: Vec<u16> = MARKER.encode_utf16().chain([0]).collect();
    let _apartment = Apartment::new()?;
    unsafe {
        let link: IShellLinkW =
            CoCreateInstance(&ShellLink, None, CLSCTX_ALL).map_err(|e| e.to_string())?;
        link.SetPath(PCWSTR(target.as_ptr()))
            .map_err(|e| e.to_string())?;
        link.SetArguments(w!("--autostart"))
            .map_err(|e| e.to_string())?;
        link.SetDescription(PCWSTR(marker.as_ptr()))
            .map_err(|e| e.to_string())?;
        let persist: IPersistFile = link.cast().map_err(|e| e.to_string())?;
        persist
            .Save(PCWSTR(name.as_ptr()), true)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
#[derive(Clone, Copy)]
pub enum Command {
    Open,
    Exit,
}
struct TrayCallbacks {
    sender: mpsc::Sender<Command>,
    slideshow: mpsc::Sender<crate::slideshow::Command>,
}
pub struct Tray {
    callbacks: Option<Arc<TrayCallbacks>>,
    _icon: TrayIcon,
    receiver: mpsc::Receiver<Command>,
    open: MenuItem,
    start: MenuItem,
    stop: MenuItem,
    exit: MenuItem,
}
impl Tray {
    pub fn new(
        english: bool,
        slideshow: mpsc::Sender<crate::slideshow::Command>,
    ) -> Result<Self, String> {
        let menu = Menu::new();
        let open = MenuItem::new("Open", true, None);
        let start = MenuItem::new("Start", true, None);
        let stop = MenuItem::new("Stop", true, None);
        let exit = MenuItem::new("Exit", true, None);
        menu.append_items(&[&open, &start, &stop, &exit])
            .map_err(|e| e.to_string())?;
        let icon = Icon::from_rgba(icon_rgba(), 64, 64).map_err(|e| e.to_string())?;
        let (sender, receiver) = mpsc::channel();
        let ids = [
            open.id().clone(),
            start.id().clone(),
            stop.id().clone(),
            exit.id().clone(),
        ];
        let callbacks = Arc::new(TrayCallbacks { sender, slideshow });
        let menu_callbacks = Arc::downgrade(&callbacks);
        let tray_callbacks = Arc::downgrade(&callbacks);
        // Upstream handlers are OnceCells: register once, keep only weak ownership.
        // Set them before creating the icon, which can already produce events.
        MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
            use crate::slideshow::Command as SlideCommand;
            let Some(callbacks) = menu_callbacks.upgrade() else {
                return;
            };
            if event.id == ids[1] {
                let _ = callbacks.slideshow.send(SlideCommand::Run(true));
                return;
            }
            if event.id == ids[2] {
                let _ = callbacks.slideshow.send(SlideCommand::Run(false));
                return;
            }
            let command = if event.id == ids[0] {
                Command::Open
            } else if event.id == ids[3] {
                let _ = callbacks.slideshow.send(SlideCommand::Run(false));
                Command::Exit
            } else {
                return;
            };
            let _ = callbacks.sender.send(command);
            crate::app::wake();
        }));
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                let Some(callbacks) = tray_callbacks.upgrade() else {
                    return;
                };
                let _ = callbacks.sender.send(Command::Open);
                crate::app::wake();
            }
        }));
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_icon(icon)
            .with_tooltip("WallpaperXar")
            .with_menu_on_left_click(false)
            .build()
            .map_err(|e| e.to_string())?;
        let value = Self {
            callbacks: Some(callbacks),
            _icon: tray,
            receiver,
            open,
            start,
            stop,
            exit,
        };
        value.language(english);
        Ok(value)
    }
    pub fn commands(&self) -> Vec<Command> {
        self.receiver.try_iter().collect()
    }
    pub fn language(&self, en: bool) {
        self.open.set_text(if en {
            "Open WallpaperXar"
        } else {
            "WallpaperXar öffnen"
        });
        self.start.set_text(if en {
            "Start slideshow"
        } else {
            "Diashow starten"
        });
        self.stop.set_text(if en {
            "Stop slideshow"
        } else {
            "Diashow stoppen"
        });
        self.exit.set_text(if en { "Exit" } else { "Beenden" });
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        // The global callbacks cannot be replaced. Invalidate their weak target
        // before native icon/menu destruction instead of attempting a second set.
        drop(self.callbacks.take());
    }
}

const LEFT: [[f32; 2]; 6] = [
    [0.08, 0.12],
    [0.31, 0.12],
    [0.61, 0.5],
    [0.31, 0.88],
    [0.08, 0.88],
    [0.38, 0.5],
];
const RIGHT: [[f32; 2]; 6] = [
    [0.92, 0.12],
    [0.69, 0.12],
    [0.39, 0.5],
    [0.69, 0.88],
    [0.92, 0.88],
    [0.62, 0.5],
];

fn inside(poly: &[[f32; 2]], x: f32, y: f32) -> bool {
    let mut result = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let [xi, yi] = poly[i];
        let [xj, yj] = poly[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            result = !result;
        }
        j = i;
    }
    result
}

pub fn icon_rgba() -> Vec<u8> {
    const SIDE: usize = 64;
    let mut rgba = Vec::with_capacity(SIDE * SIDE * 4);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let px = (x as f32 + 0.5) / SIDE as f32;
            let py = (y as f32 + 0.5) / SIDE as f32;
            let pixel = if inside(&RIGHT, px, py) {
                if py < 0.5 {
                    [212, 248, 255, 255]
                } else {
                    [30, 207, 238, 255]
                }
            } else if inside(&LEFT, px, py) {
                if py < 0.5 {
                    [170, 182, 191, 255]
                } else {
                    [85, 100, 111, 255]
                }
            } else {
                [17, 23, 28, 255]
            };
            rgba.extend_from_slice(&pixel);
        }
    }
    rgba
}
