//! Only Windows' per-monitor wallpaper API; never writes into image folders.
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Monitor {
    pub id: String,
    pub width: i32,
    pub height: i32,
    pub x: i32,
    pub y: i32,
}

#[cfg(windows)]
mod native {
    use super::*;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL,
        COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{DesktopWallpaper, IDesktopWallpaper};

    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe {
                CoUninitialize();
            }
        }
    }

    fn with_wallpaper<T>(
        f: impl FnOnce(&IDesktopWallpaper) -> windows::core::Result<T>,
    ) -> Result<T, String> {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED)
                .ok()
                .map_err(|e| e.to_string())?;
            let _apartment = Apartment;
            let api: IDesktopWallpaper =
                CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL).map_err(|e| e.to_string())?;
            f(&api).map_err(|e| e.to_string())
        }
    }

    pub fn monitors() -> Result<Vec<Monitor>, String> {
        with_wallpaper(|api| unsafe {
            let mut list = Vec::new();
            for index in 0..api.GetMonitorDevicePathCount()? {
                let ptr = api.GetMonitorDevicePathAt(index)?;
                let id = ptr.to_string();
                CoTaskMemFree(Some(ptr.0.cast()));
                let Ok(id) = id else { continue };
                let wide: Vec<u16> = id.encode_utf16().chain([0]).collect();
                if let Ok(r) = api.GetMonitorRECT(PCWSTR(wide.as_ptr())) {
                    if r.right > r.left && r.bottom > r.top {
                        list.push(Monitor {
                            id,
                            width: r.right - r.left,
                            height: r.bottom - r.top,
                            x: r.left,
                            y: r.top,
                        });
                    }
                }
            }
            list.sort_by_key(|m| (m.x, m.y));
            Ok(list)
        })
    }

    pub fn set(id: &str, path: &Path) -> Result<(), String> {
        if id.is_empty() {
            return Err("Missing monitor ID".into());
        }
        let absolute = path.canonicalize().map_err(|e| e.to_string())?;
        // Strip the extended path prefix via display-independent UTF-16 conversion where possible.
        let mut wide: Vec<u16> = absolute.as_os_str().encode_wide().collect();
        let prefix: Vec<u16> = r"\\?\".encode_utf16().collect();
        let unc: Vec<u16> = r"\\?\UNC\".encode_utf16().collect();
        if wide.starts_with(&unc) {
            wide.splice(..unc.len(), [92, 92]);
        } else if wide.starts_with(&prefix) {
            wide.drain(..prefix.len());
        }
        wide.push(0);
        let monitor: Vec<u16> = id.encode_utf16().chain([0]).collect();
        with_wallpaper(|api| unsafe {
            api.SetWallpaper(PCWSTR(monitor.as_ptr()), PCWSTR(wide.as_ptr()))
        })
    }
}
#[cfg(windows)]
pub use native::{monitors, set};
#[cfg(not(windows))]
pub fn monitors() -> Result<Vec<Monitor>, String> {
    Err("Windows required".into())
}
#[cfg(not(windows))]
pub fn set(_: &str, _: &Path) -> Result<(), String> {
    Err("Windows required".into())
}

pub fn supported(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
        ["jpg", "jpeg", "png", "bmp", "webp"]
            .iter()
            .any(|x| e.eq_ignore_ascii_case(x))
    })
}

/// Choose directly from a directory; retain only a bounded number of paths.
pub fn next_in_folder(
    folder: &Path,
    current: Option<&Path>,
    shuffle: bool,
) -> Result<Option<PathBuf>, String> {
    let entries = std::fs::read_dir(folder).map_err(|e| e.to_string())?;
    let paths = entries.filter_map(|entry| {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => return Some(Err(e.to_string())),
        };
        match entry.file_type() {
            Ok(kind) if kind.is_file() => {
                let path = entry.path();
                supported(&path).then_some(Ok(path))
            }
            Ok(_) => None,
            Err(e) => Some(Err(e.to_string())),
        }
    });
    select_next(paths, current, shuffle)
}
/// Sorted playback keeps the minimum and next-greater path; shuffle uses
/// reservoir sampling over every alternative, without retaining a file list.
fn select_next(
    paths: impl IntoIterator<Item = Result<PathBuf, String>>,
    current: Option<&Path>,
    shuffle: bool,
) -> Result<Option<PathBuf>, String> {
    use rand::Rng;
    let mut first: Option<PathBuf> = None;
    let mut selected: Option<PathBuf> = None;
    let mut alternatives = 0usize;
    let mut rng = rand::rng();
    for path in paths {
        let path = path?;
        if shuffle {
            if Some(path.as_path()) == current {
                first = Some(path);
                continue;
            }
            alternatives += 1;
            if rng.random_range(0..alternatives) == 0 {
                selected = Some(path);
            }
        } else {
            if first.as_ref().is_none_or(|p| path.as_path() < p.as_path()) {
                first = Some(path.clone());
            }
            if current.is_none_or(|p| path.as_path() > p)
                && selected
                    .as_ref()
                    .is_none_or(|p| path.as_path() < p.as_path())
            {
                selected = Some(path);
            }
        }
    }
    Ok(selected.or(first))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn supported_formats() {
        for file in ["a.WEBP", "a.png", "a.JPG", "a.jpeg", "a.bmp"] {
            assert!(supported(Path::new(file)));
        }
        assert!(!supported(Path::new("a.webp.exe")));
    }
    #[test]
    fn next_image_wraps_and_shuffle_avoids_repeat() {
        let files = [
            PathBuf::from("c.jpg"),
            PathBuf::from("a.png"),
            PathBuf::from("b.webp"),
        ];
        let choose = |current: Option<&Path>, shuffle| {
            select_next(files.iter().cloned().map(Ok), current, shuffle).unwrap()
        };
        assert_eq!(choose(None, false), Some(files[1].clone()));
        assert_eq!(choose(Some(&files[1]), false), Some(files[2].clone()));
        assert_eq!(choose(Some(&files[0]), false), Some(files[1].clone()));
        assert_eq!(
            choose(Some(Path::new("b.png")), false),
            Some(files[2].clone())
        );
        for _ in 0..32 {
            assert_ne!(choose(Some(&files[0]), true), Some(files[0].clone()));
        }
        assert_eq!(
            select_next([Ok(files[0].clone())], Some(&files[0]), true).unwrap(),
            Some(files[0].clone())
        );
        assert!(select_next(std::iter::empty(), None, false)
            .unwrap()
            .is_none());
        assert!(select_next([Ok(files[0].clone()), Err("read error".into())], None, true).is_err());
    }
}
