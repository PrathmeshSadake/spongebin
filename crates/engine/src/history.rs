use crate::{files, paths::data_dir};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    pub run: String,
    pub time: u64,
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    /// "trash", "delete" or "restore"
    pub action: String,
    pub trashed_to: Option<PathBuf>,
    pub error: Option<String>,
    #[serde(default)]
    pub restored: bool,
}

fn file() -> PathBuf {
    data_dir().join("history.jsonl")
}

pub fn append(entries: &[Entry]) -> Result<(), String> {
    std::fs::create_dir_all(data_dir()).map_err(|e| e.to_string())?;
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(file()).map_err(|e| e.to_string())?;
    let mut buf = String::new();
    for e in entries {
        buf.push_str(&serde_json::to_string(e).unwrap());
        buf.push('\n');
    }
    f.write_all(buf.as_bytes()).map_err(|e| e.to_string())
}

/// Newest first, with restores folded into the entry they undid.
pub fn load(limit: usize) -> Vec<Entry> {
    let text = std::fs::read_to_string(file()).unwrap_or_default();
    let mut all: Vec<Entry> = text.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    let undone: std::collections::HashSet<String> =
        all.iter().filter(|e| e.action == "restore" && e.error.is_none()).map(|e| e.id.clone()).collect();
    all.retain(|e| e.action != "restore");
    all.iter_mut().for_each(|e| e.restored = undone.contains(&e.id));
    all.reverse();
    all.truncate(limit);
    all
}

#[derive(Serialize)]
pub struct Undo {
    pub restored: usize,
    pub failed: Vec<(PathBuf, String)>,
}

/// Puts back everything from one cleanup that was moved to the Trash.
pub fn undo(run: &str) -> Result<Undo, String> {
    let mut out = Undo { restored: 0, failed: vec![] };
    let mut log = vec![];
    for e in load(usize::MAX).into_iter().filter(|e| e.run == run && e.action == "trash" && e.error.is_none() && !e.restored) {
        match files::put_back(&e.path, e.trashed_to.as_deref()) {
            Ok(()) => {
                out.restored += 1;
                log.push(Entry { action: "restore".into(), time: crate::now(), ..e });
            }
            Err(m) => out.failed.push((e.path, m)),
        }
    }
    append(&log)?;
    Ok(out)
}
