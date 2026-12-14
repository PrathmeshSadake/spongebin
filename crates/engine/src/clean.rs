use crate::{files, guard, history, paths, settings, size, Item, DAY};
use serde::Serialize;
use std::collections::HashSet;
use std::path::PathBuf;

#[derive(Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub run: String,
    pub dry_run: bool,
    pub permanent: bool,
    pub removed: usize,
    pub freed: u64,
    pub cleaned_ids: Vec<String>,
    pub problems: Vec<Problem>,
    /// Exactly the paths that were, or in a dry run would be, removed.
    pub paths: Vec<PathBuf>,
}

#[derive(Debug, Serialize, Clone)]
pub struct Problem {
    pub path: PathBuf,
    pub reason: String,
}

/// The exact paths an item stands for right now.
pub fn targets(item: &Item) -> Vec<PathBuf> {
    if !item.contents_only {
        return item.paths.iter().filter(|p| p.symlink_metadata().is_ok()).cloned().collect();
    }
    let cutoff = crate::now().saturating_sub(item.min_age_days * DAY);
    item.paths.iter().flat_map(|d| paths::children(d))
        .filter(|p| item.min_age_days == 0 || crate::scan::newest(p, 2).is_some_and(|m| m < cutoff))
        .collect()
}

pub fn remove(items: &[Item], permanent: bool, dry_run: bool, mut progress: impl FnMut(usize, usize, &str)) -> Result<Report, String> {
    let settings = settings::load()?;
    let run = format!("{}-{}", crate::now(), std::process::id());
    let mut rep = Report { run: run.clone(), dry_run, permanent, ..Default::default() };
    let mut gone = HashSet::new();

    if !dry_run && settings.snapshot_before && cfg!(target_os = "macos") {
        crate::sys::run("/usr/bin/tmutil", &["localsnapshot"]).map_err(|e| format!("The safety snapshot failed, so nothing was removed: {e}"))?;
    }
    for (i, item) in items.iter().enumerate() {
        progress(i, items.len(), &item.name);
        if let Some(why) = keep_duplicate(item, &gone) {
            rep.problems.push(Problem { path: item.paths[0].clone(), reason: why.into() });
            continue;
        }
        gone.insert(item.paths[0].clone());
        let (mut ok, mut log) = (true, vec![]);
        for p in targets(item) {
            if let Err(reason) = guard::check(&p, &settings) {
                // A rule that empties a folder just steps around protected entries inside it.
                ok = false;
                rep.problems.push(Problem { path: p, reason });
                continue;
            }
            let bytes = size::of(&p);
            if dry_run {
                rep.freed += bytes;
                rep.paths.push(p);
                continue;
            }
            let result = if permanent { files::delete(&p).map(|_| None) } else { files::trash(&p) };
            let (trashed_to, error) = match result {
                Ok(t) => {
                    rep.removed += 1;
                    rep.freed += bytes;
                    rep.paths.push(p.clone());
                    (t, None)
                }
                Err(e) => {
                    ok = false;
                    rep.freed += bytes.saturating_sub(size::of(&p)) * permanent as u64;
                    rep.problems.push(Problem { path: p.clone(), reason: e.clone() });
                    (None, Some(e))
                }
            };
            log.push(history::Entry {
                id: format!("{run}-{i}-{}", log.len()),
                run: run.clone(),
                time: crate::now(),
                name: if item.owner.is_empty() || item.owner == item.name { item.name.clone() } else { format!("{}: {}", item.owner, item.name) },
                path: p,
                size: bytes,
                action: if permanent { "delete" } else { "trash" }.into(),
                trashed_to,
                error,
                restored: false,
            });
        }
        // Written after every item, so the record survives a crash halfway through.
        if !log.is_empty() {
            history::append(&log).map_err(|e| format!("Stopped, because the history can't be written: {e}"))?;
        }
        if ok && !dry_run {
            rep.cleaned_ids.push(item.id.clone());
        }
    }
    progress(items.len(), items.len(), "");
    Ok(rep)
}

/// Why a duplicate must stay, if it must: it changed since the scan, or no other copy is left.
fn keep_duplicate(item: &Item, gone: &HashSet<PathBuf>) -> Option<&'static str> {
    item.set.as_ref()?;
    let p = &item.paths[0];
    let len = p.metadata().ok()?.len();
    if paths::mtime(p) != item.modified {
        return Some("Kept, because it changed since the scan");
    }
    let other = item.copies.iter().any(|c| !gone.contains(c) && c.symlink_metadata().is_ok_and(|m| m.is_file() && m.len() == len));
    (!other).then_some("Kept, because it's the last copy")
}

/// Deletes what is in the Trash for good.
pub fn empty_trash() -> Result<u64, String> {
    if cfg!(windows) {
        return crate::sys::run("powershell", &["-NoProfile", "-Command", "Clear-RecycleBin -Force -ErrorAction SilentlyContinue"]).map(|_| 0);
    }
    let dir = paths::home().join(".Trash");
    let list = std::fs::read_dir(&dir).map_err(|_| "macOS blocked access to the Trash. Allow Full Disk Access, or empty it from the Dock.")?;
    let (mut freed, mut failed) = (0, 0);
    for p in list.flatten().map(|e| e.path()) {
        let s = size::of(&p);
        match files::delete(&p) {
            Ok(()) => freed += s,
            Err(_) => failed += 1,
        }
    }
    if failed > 0 { Err(format!("{failed} items couldn't be deleted. Try emptying the Trash from the Dock.")) } else { Ok(freed) }
}

pub fn trash_size() -> Option<u64> {
    if cfg!(windows) {
        return None;
    }
    let dir = paths::home().join(".Trash");
    std::fs::read_dir(&dir).ok()?;
    Some(size::of(&dir))
}
