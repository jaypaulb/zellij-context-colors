//! TOML config: ~/.config/zellij/context-colors.toml
//!
//! Format:
//!   [colors]
//!   "hal/~"              = "#123456FF"
//!   "halbuntu/~"         = "#226644FF"

use crate::color::Rgba;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub colors: HashMap<String, Rgba>,
}

impl Config {
    pub fn load_from(path: &Path) -> Result<Self, String> {
        match std::fs::read_to_string(path) {
            Ok(text) => toml::from_str::<Config>(&text).map_err(|e| e.to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Atomic write: serialise to TOML, write to `<path>.tmp`, then rename over `<path>`.
    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let text = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = tmp_path(path);
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())?;
        Ok(())
    }
}

fn tmp_path(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(".tmp");
    PathBuf::from(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn tempdir() -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("zcc-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn missing_file_yields_empty_config() {
        let dir = tempdir();
        let path = dir.join("nope.toml");
        let cfg = Config::load_from(&path).unwrap();
        assert!(cfg.colors.is_empty());
    }

    #[test]
    fn round_trip_preserves_entries() {
        let dir = tempdir();
        let path = dir.join("ctx.toml");
        let mut cfg = Config::default();
        cfg.colors.insert("hal/~".into(), Rgba::parse("#123456FF").unwrap());
        cfg.colors.insert("halbuntu/~".into(), Rgba::parse("#226644FF").unwrap());
        cfg.save_to(&path).unwrap();
        let loaded = Config::load_from(&path).unwrap();
        assert_eq!(loaded.colors, cfg.colors);
    }

    #[test]
    fn unparseable_file_returns_err_without_clobbering() {
        let dir = tempdir();
        let path = dir.join("bad.toml");
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(b"this is not valid toml = = =").unwrap();
        let err = Config::load_from(&path);
        assert!(err.is_err(), "expected parse error, got {:?}", err);
        // Caller is responsible for not overwriting; we just ensure load returns Err.
    }

    #[test]
    fn save_creates_parent_directories() {
        let dir = tempdir();
        let path = dir.join("nested/deep/ctx.toml");
        let mut cfg = Config::default();
        cfg.colors.insert("a/b".into(), Rgba::parse("#FFFFFFFF").unwrap());
        cfg.save_to(&path).unwrap();
        assert!(path.exists());
    }
}
