//! The cleaning engine. It has no UI code: the desktop app and the CLI both call into it.
pub mod analyze;
pub mod apps;
pub mod brand;
pub mod clean;
pub mod files;
pub mod guard;
pub mod history;
pub mod leftovers;
pub mod network;
pub mod optimize;
pub mod paths;
pub mod projects;
pub mod rules;
pub mod scan;
pub mod schedule;
pub mod sensors;
pub mod settings;
pub mod size;
pub mod startup;
pub mod status;
pub mod sys;
pub mod tools;
pub mod updates;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Safety {
    /// Rebuilt automatically. Selected by default.
    Safe,
    /// Harmless for most people, but worth a look. Never selected by default.
    Review,
    /// Holds data that cannot be rebuilt. Shown apart and kept out of totals.
    Risky,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    pub id: String,
    /// The rule that found it, if one did.
    #[serde(default)]
    pub rule: String,
    pub group: String,
    pub name: String,
    pub owner: String,
    /// What the folder is.
    pub what: String,
    /// What happens after it is removed.
    pub rebuild: String,
    pub safety: Safety,
    pub paths: Vec<PathBuf>,
    /// Remove what is inside the folder and keep the folder itself.
    pub contents_only: bool,
    /// With `contents_only`, leave entries newer than this many days.
    pub min_age_days: u64,
    pub size: u64,
    pub modified: Option<u64>,
    pub selected: bool,
    pub note: Option<String>,
    /// Duplicate set this file belongs to. One file per set always survives.
    pub set: Option<String>,
    /// The other copies in the set, checked on disk right before a removal.
    #[serde(default)]
    pub copies: Vec<PathBuf>,
}

impl Item {
    pub fn new(group: &str, name: &str, path: PathBuf) -> Item {
        Item {
            id: id_for(group, &path),
            rule: String::new(),
            group: group.into(),
            name: name.into(),
            owner: String::new(),
            what: String::new(),
            rebuild: String::new(),
            safety: Safety::Review,
            paths: vec![path],
            contents_only: false,
            min_age_days: 0,
            size: 0,
            modified: None,
            selected: false,
            note: None,
            set: None,
            copies: vec![],
        }
    }
}

pub fn id_for(group: &str, path: &std::path::Path) -> String {
    let h = blake3::hash(format!("{group}\0{}", path.display()).as_bytes());
    h.to_hex()[..16].to_string()
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub const DAY: u64 = 86_400;
