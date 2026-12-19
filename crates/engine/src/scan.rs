use crate::rules::{self, Mode};
use crate::{guard, leftovers, paths, projects, settings::Settings, size, sys, Item, Safety, DAY};
use rayon::prelude::*;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

const MIN_SIZE: u64 = 100_000;

/// Scans everything the Clean screen shows. `found` is called as each group finishes.
pub fn clean(settings: &Settings, node_modules: bool, found: impl Fn(&str, &[Item]) + Sync) -> Vec<Item> {
    let procs = sys::running_processes();
    let mut steps: Vec<(&str, Box<dyn Fn() -> Vec<Item> + Sync + Send>)> = vec![];
    for g in ["browser", "app", "developer", "ai", "system", "privacy", "personal"] {
        let procs = &procs;
        steps.push((g, Box::new(move || {
            let mut v = from_rules(g, procs);
            if g == "app" {
                v.extend(other_caches());
            }
            v
        })));
    }
    steps.push(("installer", Box::new(installers)));
    steps.push(("leftover", Box::new(leftovers::orphans)));
    if node_modules {
        steps.push(("node_modules", Box::new(|| projects::items(&settings.project_roots, true))));
    }
    steps.par_iter().flat_map(|(g, f)| {
        let v = finish(f(), settings);
        found(g, &v);
        v
    }).collect()
}

/// Drops what the guard would refuse, so the list never offers something that can't be removed.
pub fn finish(mut items: Vec<Item>, settings: &Settings) -> Vec<Item> {
    items.retain(|i| i.contents_only || i.paths.iter().all(|p| guard::check(p, settings).is_ok()));
    let mut seen = HashSet::new();
    items.retain(|i| seen.insert(i.id.clone()));
    items.sort_by(|a, b| b.size.cmp(&a.size));
    items
}

fn from_rules(group: &str, procs: &HashSet<String>) -> Vec<Item> {
    let rules: Vec<_> = rules::all().iter().filter(|r| r.group == group).collect();
    rules.par_iter().flat_map(|r| {
        let mut paths: Vec<PathBuf> = r.patterns().iter().flat_map(|p| paths::resolve(p))
            .filter(|p| !paths::privacy_gated(p)).collect();
        // A path inside another one is already covered by it.
        paths.sort();
        paths.dedup_by(|b, a| b.starts_with(&*a));
        if r.mode == Mode::Each {
            paths = paths.iter().flat_map(|p| paths::children(p)).filter(|p| !p.ends_with(".DS_Store")).collect();
        }
        if r.keep_newest {
            let latest = paths.iter().filter_map(|p| paths::mtime(p)).max();
            paths.retain(|p| paths::mtime(p) != latest);
        }
        let sole = r.mode != Mode::Each;
        let cutoff = crate::now().saturating_sub(r.min_age_days * DAY);
        if r.mode != Mode::Contents && r.min_age_days > 0 {
            paths.retain(|p| newest(p, 2).is_some_and(|m| m < cutoff));
        }
        if paths.is_empty() {
            return vec![];
        }
        let groups: Vec<Vec<PathBuf>> = if sole { vec![paths] } else { paths.into_iter().map(|p| vec![p]).collect() };
        let running = r.process.iter().any(|p| procs.contains(p));
        groups.into_par_iter().filter_map(|ps| {
            let name = if sole { r.name.clone().unwrap_or_else(|| r.app.clone()) } else { pretty_child(&ps[0]) };
            let mut i = Item::new(group, &name, ps[0].clone());
            i.id = crate::id_for(&r.id, &ps[0]);
            i.rule = r.id.clone();
            i.owner = r.app.clone();
            i.what = r.what.clone();
            i.rebuild = r.rebuild.clone();
            i.safety = r.safety;
            i.paths = ps;
            i.contents_only = r.mode == Mode::Contents;
            i.min_age_days = if i.contents_only { r.min_age_days } else { 0 };
            i.size = crate::clean::targets(&i).par_iter().map(|p| size::of(p)).sum();
            i.modified = i.paths.iter().filter_map(|p| newest(p, 1)).max();
            i.selected = r.safety == Safety::Safe && !running;
            if r.id.ends_with("-worktrees") {
                // Cleanable only when Git says nothing in it would be lost.
                match crate::tools::worktree_state(&i.paths[0]) {
                    Ok(()) => { i.safety = Safety::Review; i.note = Some("Everything in it is saved on a branch".into()); }
                    Err(why) => i.note = Some(why),
                }
            }
            if running {
                i.note = Some(format!("Quit {} first", r.app));
            }
            // Browser history and cookies are small but still worth listing.
            (i.size >= MIN_SIZE || (group == "privacy" && i.size > 0)).then_some(i)
        }).collect::<Vec<_>>()
    }).collect()
}

/// Newest change within a few levels. A folder's own date doesn't move when files deep inside change.
pub fn newest(p: &Path, depth: u32) -> Option<u64> {
    let own = paths::mtime(p);
    if depth == 0 || !p.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return own;
    }
    paths::children(p).iter().filter_map(|c| newest(c, depth - 1)).max().max(own)
}

/// Claude Code names project folders after the path, with every slash turned into a dash.
fn pretty_child(p: &Path) -> String {
    let n = paths::file_name(p);
    // Codex files sessions under year/month.
    if n.len() == 2 && n.chars().all(|c| c.is_ascii_digit()) {
        return format!("{}-{n}", p.parent().map(paths::file_name).unwrap_or_default());
    }
    let home = paths::home().to_string_lossy().replace(['/', '\\', '.', ':'], "-");
    if let Some(rest) = n.strip_prefix(&home) {
        return if rest.is_empty() { "Home folder".into() } else { rest.trim_start_matches('-').to_string() };
    }
    n.strip_prefix("models--").map(|s| s.replace("--", "/")).unwrap_or(n)
}

/// Folders in ~/Library/Caches that no rule names. Apple's own are left to macOS.
fn other_caches() -> Vec<Item> {
    if !cfg!(target_os = "macos") {
        return vec![];
    }
    let named: Vec<PathBuf> = rules::all().iter().flat_map(|r| r.patterns()).flat_map(|p| paths::resolve(p)).collect();
    paths::children(&paths::home().join("Library/Caches")).into_par_iter().filter_map(|p| {
        let n = paths::file_name(&p);
        let apple = n.starts_with("com.apple.") || n.starts_with('.')
            || ["CloudKit", "FamilyCircle", "GeoServices", "PassKit", "SentryCrash"].contains(&n.as_str());
        if apple || !p.is_dir() || named.iter().any(|k| k.starts_with(&p) || p.starts_with(k)) {
            return None;
        }
        let mut i = Item::new("app", &n, p.clone());
        i.owner = n.clone();
        i.what = "A cache this app keeps in the standard cache folder.".into();
        i.rebuild = "Apps are expected to rebuild anything stored here.".into();
        i.size = size::of(&p);
        i.modified = newest(&p, 1);
        i.safety = Safety::Safe;
        // Unknown owner, so leave it alone if it changed in the last day: it's probably in use.
        i.selected = i.modified.is_some_and(|m| crate::now().saturating_sub(m) > DAY);
        if !i.selected {
            i.note = Some("Used in the last day".into());
        }
        (i.size >= MIN_SIZE * 10).then_some(i)
    }).collect()
}

fn installers() -> Vec<Item> {
    let home = paths::home();
    let mut v = vec![];
    for dir in ["Downloads", "Desktop"] {
        for p in paths::children(&home.join(dir)) {
            let ext = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
            let name = paths::file_name(&p);
            let installer = match ext.as_str() {
                "dmg" | "pkg" | "mpkg" | "iso" | "xip" | "msi" | "msix" | "appx" => true,
                "exe" => { let l = name.to_lowercase(); l.contains("setup") || l.contains("install") }
                _ => false,
            };
            let archive = matches!(ext.as_str(), "zip" | "7z" | "rar");
            if !p.is_file() || !(installer || archive) {
                continue;
            }
            let mut i = Item::new("installer", &name, p.clone());
            i.owner = dir.into();
            i.size = size::of(&p);
            i.modified = paths::mtime(&p);
            if i.size < MIN_SIZE * 10 {
                continue;
            }
            if installer {
                i.what = "An installer or disk image.".into();
                i.rebuild = "Not needed once the app is installed. Download it again if you need it.".into();
                i.safety = Safety::Safe;
                i.selected = i.modified.is_some_and(|m| crate::now().saturating_sub(m) > 14 * DAY);
                if !i.selected {
                    i.note = Some("Less than two weeks old".into());
                }
            } else {
                i.what = "An archive. It may hold files you have nowhere else.".into();
                i.rebuild = "Can't be rebuilt. Check what's in it first.".into();
            }
            v.push(i);
        }
    }
    v
}
