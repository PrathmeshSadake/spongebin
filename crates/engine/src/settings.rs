use crate::paths::{data_dir, home};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Never removed, and nothing that contains them is removed.
    pub protected: Vec<PathBuf>,
    pub project_roots: Vec<PathBuf>,
    pub include_node_modules: bool,
    /// false = Trash / Recycle Bin.
    pub permanent: bool,
    pub snapshot_before: bool,
    pub schedule: String,
    pub sidebar_collapsed: bool,
    /// What the greeting calls the user. Never leaves this computer.
    pub name: String,
    /// Uninstall from the list without the dialog.
    pub quick_uninstall: bool,
    pub hide_ai: bool,
    /// Kept at the top of the process list.
    pub pinned: Vec<String>,
    pub theme: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            protected: vec![],
            project_roots: vec![home()],
            include_node_modules: false,
            permanent: false,
            snapshot_before: false,
            schedule: "off".into(),
            sidebar_collapsed: false,
            name: String::new(),
            quick_uninstall: false,
            hide_ai: false,
            pinned: vec![],
            theme: "system".into(),
        }
    }
}

fn file() -> PathBuf {
    data_dir().join("settings.json")
}

/// An unreadable settings file is an error, not a reset: falling back to defaults would
/// silently drop the list of protected paths.
pub fn load() -> Result<Settings, String> {
    match std::fs::read_to_string(file()) {
        Ok(s) => serde_json::from_str(&s).map_err(|e| format!("Settings can't be read ({e}). Nothing will be removed until {} is fixed or deleted.", file().display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
        Err(e) => Err(format!("Settings can't be read: {e}")),
    }
}

pub fn save(s: &Settings) -> Result<(), String> {
    let io = |e: std::io::Error| format!("Couldn't save settings: {e}");
    std::fs::create_dir_all(data_dir()).map_err(io)?;
    let tmp = file().with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(s).unwrap()).map_err(io)?;
    std::fs::rename(&tmp, file()).map_err(io)
}
