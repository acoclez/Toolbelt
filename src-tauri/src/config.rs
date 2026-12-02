use serde::{Deserialize, Serialize};
use std::{fs, io, path::PathBuf};
use tauri::{AppHandle, Manager};

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Config {
    pub modules: Modules,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Modules {
    pub autoclicker: bool,
    pub screenshot: bool,
    pub macros: bool,
    pub recorder: bool,
    pub remap: bool,
}

impl Default for Modules {
    fn default() -> Self {
        Self { autoclicker: true, screenshot: true, macros: true, recorder: true, remap: true }
    }
}

impl Modules {
    pub fn get_mut(&mut self, id: &str) -> Option<&mut bool> {
        match id {
            "autoclicker" => Some(&mut self.autoclicker),
            "screenshot" => Some(&mut self.screenshot),
            "macros" => Some(&mut self.macros),
            "recorder" => Some(&mut self.recorder),
            "remap" => Some(&mut self.remap),
            _ => None,
        }
    }
}

fn path(app: &AppHandle) -> tauri::Result<PathBuf> {
    Ok(app.path().app_config_dir()?.join("config.json"))
}

impl Config {
    /// Missing file gives defaults. An unreadable file is kept as config.json.bak
    /// so the next save doesn't silently destroy the user's settings.
    pub fn load(app: &AppHandle) -> Self {
        let Ok(path) = path(app) else { return Self::default() };
        let Ok(text) = fs::read_to_string(&path) else { return Self::default() };
        serde_json::from_str(&text).unwrap_or_else(|e| {
            eprintln!("config.json is invalid ({e}), backing it up and using defaults");
            let _ = fs::rename(&path, path.with_extension("json.bak"));
            Self::default()
        })
    }

    /// Writes to a temp file then renames, so a crash mid-write can't corrupt the config.
    pub fn save(&self, app: &AppHandle) -> io::Result<()> {
        let path = path(app).map_err(io::Error::other)?;
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_file_fills_defaults() {
        let c: Config = serde_json::from_str(r#"{"modules":{"remap":false}}"#).unwrap();
        assert!(!c.modules.remap);
        assert!(c.modules.autoclicker);
    }

    #[test]
    fn unknown_module_is_rejected() {
        assert!(Modules::default().get_mut("nope").is_none());
        assert!(Modules::default().get_mut("macros").is_some());
    }
}
