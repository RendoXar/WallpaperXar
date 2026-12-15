//! Local preferences only. No image cache or registry access.
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

pub const MAX_INTERVAL: u32 = 359999;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum TimeUnit {
    Seconds,
    Minutes,
    Hours,
}
impl TimeUnit {
    pub fn factor(self) -> u32 {
        match self {
            Self::Seconds => 1,
            Self::Minutes => 60,
            Self::Hours => 3600,
        }
    }
    pub fn suitable(seconds: u32) -> Self {
        if seconds.is_multiple_of(3600) {
            Self::Hours
        } else if seconds.is_multiple_of(60) {
            Self::Minutes
        } else {
            Self::Seconds
        }
    }
    pub fn amount(self, seconds: u32) -> f64 {
        f64::from(seconds) / f64::from(self.factor())
    }
    pub fn seconds(self, amount: f64) -> u32 {
        if !amount.is_finite() {
            return 1;
        }
        (amount * f64::from(self.factor()))
            .round()
            .clamp(1.0, f64::from(MAX_INTERVAL)) as u32
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Assignment {
    pub folder: Option<PathBuf>,
    pub seconds: u32,
    pub shuffle: bool,
    pub enabled: bool,
    pub unit: Option<TimeUnit>,
    // Separate from the remembered interval so older settings and rollback remain readable.
    pub manual: bool,
}
impl Default for Assignment {
    fn default() -> Self {
        Self {
            folder: None,
            seconds: 60,
            shuffle: true,
            enabled: true,
            unit: None,
            manual: false,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Settings {
    pub english: bool,
    pub auto_update: bool,
    pub monitors: BTreeMap<String, Assignment>,
    pub start_slideshow: bool,
    pub start_hidden: bool,
    pub close_to_tray: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            english: false,
            auto_update: false,
            monitors: BTreeMap::new(),
            start_slideshow: true,
            start_hidden: false,
            close_to_tray: true,
        }
    }
}
fn path() -> Result<PathBuf, String> {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .map(|p| {
            p.join("RendoXar")
                .join("WallpaperXar")
                .join("settings.json")
        })
        .ok_or_else(|| "APPDATA unavailable".into())
}
fn stale(dir: &Path) -> std::io::Result<()> {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let parts: Vec<_> = name.split('.').collect();
        if parts.len() != 4
            || parts[0] != "settings"
            || parts[3] != "tmp"
            || parts[1].parse::<u32>().is_err()
            || parts[2].parse::<u128>().is_err()
        {
            continue;
        }
        let meta = fs::symlink_metadata(entry.path())?;
        if meta.is_file()
            && meta
                .modified()?
                .elapsed()
                .is_ok_and(|age| age.as_secs() > 86400)
        {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}
impl Settings {
    pub fn load() -> Result<Self, String> {
        let path = path()?;
        stale(path.parent().ok_or("Missing parent")?).map_err(|e| e.to_string())?;
        match fs::read(path) {
            Ok(bytes) => {
                let mut s: Self = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
                for a in s.monitors.values_mut() {
                    a.seconds = a.seconds.clamp(1, MAX_INTERVAL);
                }
                Ok(s)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.to_string()),
        }
    }
    pub fn save(&self) -> Result<(), String> {
        self.save_at(&path()?)
    }
    fn save_at(&self, path: &Path) -> Result<(), String> {
        // Also protect a file that became unreadable after a successful initial load.
        match fs::read(path) {
            Ok(bytes) => {
                serde_json::from_slice::<Self>(&bytes)
                    .map_err(|e| format!("Existing preferences unreadable; left unchanged: {e}"))?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(format!(
                    "Existing preferences unreadable; left unchanged: {e}"
                ))
            }
        }
        let parent = path.parent().ok_or("Missing parent")?;
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let tmp = path.with_extension(format!(
            "{}.{}.tmp",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_nanos()
        ));
        let bytes = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&tmp)
            .map_err(|e| e.to_string())?;
        let result = (|| {
            file.write_all(&bytes)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&tmp, path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result.map_err(|e| e.to_string())
    }
    pub fn reset() -> Result<(), String> {
        Self::reset_at(&path()?)
    }
    fn reset_at(path: &Path) -> Result<(), String> {
        // Finish fallible temporary-file cleanup before deleting preferences.
        if let Some(dir) = path.parent() {
            stale(dir).map_err(|e| e.to_string())?;
        }
        match fs::remove_file(path) {
            Ok(()) => (),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
            Err(e) => return Err(e.to_string()),
        }
        if let Some(dir) = path.parent() {
            let _ = fs::remove_dir(dir);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_preferences_are_preserved_until_explicit_reset() {
        let dir = std::env::temp_dir().join(format!(
            "wallpaperxar-settings-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("settings.json");
        let broken = b"{invalid configuration";
        fs::write(&path, broken).unwrap();
        assert!(Settings::default().save_at(&path).is_err());
        assert_eq!(fs::read(&path).unwrap(), broken);
        let unrelated = dir.join("unrelated.txt");
        fs::write(&unrelated, b"keep").unwrap();
        Settings::reset_at(&path).unwrap();
        assert!(!path.exists());
        assert_eq!(fs::read(&unrelated).unwrap(), b"keep");
        let mut valid = Settings {
            english: true,
            ..Default::default()
        };
        valid.save_at(&path).unwrap();
        assert_eq!(
            serde_json::from_slice::<Settings>(&fs::read(&path).unwrap()).unwrap(),
            valid
        );
        valid.english = false;
        valid.save_at(&path).unwrap();
        assert_eq!(
            serde_json::from_slice::<Settings>(&fs::read(&path).unwrap()).unwrap(),
            valid
        );
        fs::remove_file(path).unwrap();
        fs::remove_file(unrelated).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn interval_units_preserve_seconds_and_bounds() {
        assert_eq!(TimeUnit::suitable(600), TimeUnit::Minutes);
        assert_eq!(TimeUnit::suitable(3600), TimeUnit::Hours);
        assert_eq!(TimeUnit::suitable(61), TimeUnit::Seconds);
        for seconds in [1, 17, 60, 61, 600, 3600, 359999] {
            for unit in [TimeUnit::Seconds, TimeUnit::Minutes, TimeUnit::Hours] {
                assert_eq!(unit.seconds(unit.amount(seconds)), seconds);
            }
        }
        assert_eq!(TimeUnit::Hours.seconds(1000.0), MAX_INTERVAL);
        assert_eq!(TimeUnit::Minutes.seconds(0.0), 1);
    }
    #[test]
    fn manual_mode_preserves_interval_and_round_trips() {
        let a = Assignment {
            seconds: 600,
            unit: Some(TimeUnit::Minutes),
            manual: true,
            ..Default::default()
        };
        let mut restored: Assignment =
            serde_json::from_slice(&serde_json::to_vec(&a).unwrap()).unwrap();
        assert_eq!(a, restored);
        restored.manual = false;
        assert_eq!(restored.seconds, 600);
        assert_eq!(restored.unit, Some(TimeUnit::Minutes));
    }
    #[test]
    fn old_preferences_keep_monitor_assignments() {
        let old:Settings=serde_json::from_str(r#"{"english":true,"monitors":{"display":{"folder":"wallpapers","seconds":17,"shuffle":false,"enabled":true}}}"#).unwrap();
        assert_eq!(old.monitors["display"].seconds, 17);
        assert!(!old.monitors["display"].manual);
        assert!(old.start_slideshow && old.close_to_tray && !old.start_hidden);
        assert_eq!(
            old,
            serde_json::from_slice::<Settings>(&serde_json::to_vec(&old).unwrap()).unwrap()
        );
    }
}
