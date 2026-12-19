//! Disk map, large files and duplicates.
use crate::{paths, rules, size, Item, Safety};
use rayon::prelude::*;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

/// Folders smaller than this are measured on demand instead of being remembered.
const REMEMBER: u64 = 1_000_000;

#[derive(Default)]
pub struct Map {
    pub root: PathBuf,
    sizes: HashMap<PathBuf, u64>,
    previous: BTreeMap<String, u64>,
    pub previous_time: Option<u64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Node {
    pub path: PathBuf,
    pub name: String,
    pub dir: bool,
    pub size: u64,
    /// Change since the last scan of the same place.
    pub growth: Option<i64>,
    pub note: Option<String>,
    /// The guard would refuse to remove it.
    pub locked: bool,
}

fn skip(p: &Path) -> bool {
    if cfg!(target_os = "macos") {
        // /System/Volumes/Data shows the same files as / a second time.
        ["/System/Volumes", "/Volumes", "/dev", "/private/var/vm", "/.vol", "/Network"].iter().any(|s| p == Path::new(s))
            || paths::privacy_gated(p) || paths::cloud(p)
    } else {
        paths::cloud(p)
    }
}

impl Map {
    pub fn scan(root: &Path, progress: &AtomicU64) -> Map {
        let sizes = Mutex::new(HashMap::new());
        measure(root, &sizes, progress);
        let sizes = sizes.into_inner().unwrap();
        let mut m = Map { root: root.to_path_buf(), sizes, ..Default::default() };
        m.compare_and_save();
        m
    }

    fn compare_and_save(&mut self) {
        let file = paths::data_dir().join("maps").join(format!("{}.json", crate::id_for("map", &self.root)));
        if let Ok((t, old)) = std::fs::read(&file).map_err(drop).and_then(|b| serde_json::from_slice::<(u64, BTreeMap<String, u64>)>(&b).map_err(drop)) {
            self.previous = old;
            self.previous_time = Some(t);
        }
        // Only big folders near the top are worth comparing later, which keeps this file small.
        let keep: BTreeMap<String, u64> = self.sizes.iter()
            .filter(|(p, s)| **s > 20_000_000 && p.strip_prefix(&self.root).is_ok_and(|r| r.components().count() <= 6))
            .map(|(p, s)| (p.display().to_string(), *s)).collect();
        let _ = std::fs::create_dir_all(file.parent().unwrap());
        let _ = std::fs::write(file, serde_json::to_vec(&(crate::now(), keep)).unwrap());
    }

    pub fn total(&self) -> u64 {
        self.sizes.get(&self.root).copied().unwrap_or(0)
    }

    pub fn list(&self, dir: &Path) -> Result<Vec<Node>, String> {
        if !dir.starts_with(&self.root) {
            return Err("This folder isn't part of the scan".into());
        }
        let rd = std::fs::read_dir(dir).map_err(|e| format!("Can't open this folder: {e}"))?;
        let set = crate::settings::load()?;
        let mut v: Vec<Node> = rd.flatten().collect::<Vec<_>>().into_par_iter().filter_map(|e| {
            let path = e.path();
            let m = e.metadata().ok()?;
            let dir = m.is_dir();
            if dir && skip(&path) {
                return None;
            }
            let size = if dir { self.sizes.get(&path).copied().unwrap_or_else(|| size::of(&path)) } else { size::allocated(&m) };
            let growth = self.previous.get(&path.display().to_string()).map(|old| size as i64 - *old as i64);
            let note = rules::describe(&path).map(|r| format!("{}: {}", r.app, r.what));
            Some(Node { locked: crate::guard::check(&path, &set).is_err(), name: paths::file_name(&path), path, dir, size, growth, note })
        }).collect();
        v.sort_by(|a, b| b.size.cmp(&a.size));
        v.truncate(500);
        Ok(v)
    }

    /// Takes a removed path out of the totals without a new scan.
    pub fn forget(&mut self, p: &Path, bytes: u64) {
        self.sizes.retain(|k, _| !k.starts_with(p));
        for a in p.ancestors().skip(1) {
            if let Some(s) = self.sizes.get_mut(a) {
                *s = s.saturating_sub(bytes);
            }
        }
    }
}

fn measure(dir: &Path, out: &Mutex<HashMap<PathBuf, u64>>, progress: &AtomicU64) -> u64 {
    let Ok(rd) = std::fs::read_dir(dir) else { return 0 };
    let (mut files, mut count, mut dirs) = (0, 0, vec![]);
    for e in rd.flatten() {
        let Ok(m) = e.metadata() else { continue };
        if m.is_dir() {
            let p = e.path();
            if !skip(&p) {
                dirs.push(p);
            }
        } else {
            files += size::allocated(&m);
            count += 1;
        }
    }
    progress.fetch_add(count, Ordering::Relaxed);
    let total = files + dirs.par_iter().map(|d| measure(d, out, progress)).sum::<u64>();
    if total >= REMEMBER {
        out.lock().unwrap().insert(dir.to_path_buf(), total);
    }
    total
}

/// Files in places where people keep their own things. Libraries, projects' packages and app data are skipped.
fn personal_files(root: &Path, min: u64) -> Vec<(PathBuf, std::fs::Metadata)> {
    let Ok(rd) = std::fs::read_dir(root) else { return vec![] };
    let at_home = root == paths::home();
    let (mut files, mut dirs) = (vec![], vec![]);
    for e in rd.flatten() {
        let Ok(m) = e.metadata() else { continue };
        let p = e.path();
        let n = paths::file_name(&p);
        if m.is_dir() {
            let no = n.starts_with('.') || n.ends_with(".app") || paths::is_media_library(&p) || skip(&p)
                || ["node_modules", "target", "Pods", "venv"].contains(&n.as_str())
                || (at_home && ["Library", "Applications", "AppData", "go"].contains(&n.as_str()));
            if !no {
                dirs.push(p);
            }
        } else if m.is_file() && m.len() >= min && !online_only(&m) {
            files.push((p, m));
        }
    }
    files.extend(dirs.par_iter().flat_map(|d| personal_files(d, min)).collect::<Vec<_>>());
    files
}

/// iCloud placeholders: reading one would download it.
#[cfg(target_os = "macos")]
fn online_only(m: &std::fs::Metadata) -> bool {
    use std::os::macos::fs::MetadataExt;
    m.st_flags() & 0x4000_0000 != 0
}
#[cfg(windows)]
fn online_only(m: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    m.file_attributes() & 0x0040_1000 != 0
}
#[cfg(not(any(windows, target_os = "macos")))]
fn online_only(_: &std::fs::Metadata) -> bool {
    false
}

fn file_item(group: &str, p: &Path, m: &std::fs::Metadata) -> Item {
    let mut i = Item::new(group, &paths::file_name(p), p.to_path_buf());
    i.owner = p.parent().map(|d| d.strip_prefix(paths::home()).unwrap_or(d).display().to_string()).unwrap_or_default();
    i.size = size::allocated(m);
    i.modified = paths::mtime(p);
    i.safety = Safety::Review;
    i
}

pub fn large_files(min: u64) -> Vec<Item> {
    let mut v: Vec<Item> = personal_files(&paths::home(), min).iter().map(|(p, m)| {
        let mut i = file_item("large", p, m);
        i.what = "One of your own files.".into();
        i.rebuild = "Can't be rebuilt.".into();
        let opened = m.accessed().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs());
        let last = opened.max(i.modified);
        if last.is_some_and(|t| crate::now().saturating_sub(t) > 180 * crate::DAY) {
            i.note = Some("Not opened in 6 months".into());
        }
        i
    }).collect();
    v.sort_by(|a, b| b.size.cmp(&a.size));
    v.truncate(300);
    v
}

fn hash(p: &Path, limit: Option<u64>) -> Option<String> {
    use std::io::Read;
    let f = std::fs::File::open(p).ok()?;
    let mut h = blake3::Hasher::new();
    let mut r = f.take(limit.unwrap_or(u64::MAX));
    let mut buf = vec![0; 1 << 18];
    loop {
        match r.read(&mut buf).ok()? {
            0 => break,
            n => { h.update(&buf[..n]); }
        }
    }
    Some(h.finalize().to_hex().to_string())
}

/// Same size, then same first 64 KB, then same full contents.
pub fn duplicates(min: u64) -> Vec<Item> {
    duplicates_in(&paths::home(), min)
}

pub fn duplicates_in(root: &Path, min: u64) -> Vec<Item> {
    type Group = Vec<(PathBuf, std::fs::Metadata)>;
    fn split(groups: Vec<Group>, limit: Option<u64>) -> Vec<(String, Group)> {
        groups.into_par_iter().flat_map(|g| {
            let mut by: HashMap<String, Group> = HashMap::new();
            for (h, f) in g.into_par_iter().filter_map(|f| Some((hash(&f.0, limit)?, f))).collect::<Vec<_>>() {
                by.entry(h).or_default().push(f);
            }
            by.into_iter().filter(|(_, g)| g.len() > 1).collect::<Vec<_>>()
        }).collect()
    }
    let mut by_len: HashMap<u64, Group> = HashMap::new();
    for f in personal_files(root, min) {
        by_len.entry(f.1.len()).or_default().push(f);
    }
    let same_len: Vec<Group> = by_len.into_values().map(distinct_files).filter(|g| g.len() > 1).collect();
    let same_start = split(same_len, Some(65_536)).into_iter().map(|g| g.1).collect();
    let mut sets = split(same_start, None);
    sets.sort_by_key(|(_, g)| std::cmp::Reverse(g[0].1.len() * (g.len() as u64 - 1)));
    sets.truncate(300);
    sets.into_iter().flat_map(|(h, mut g)| {
        g.sort_by_key(|(p, _)| paths::mtime(p)); // oldest first: usually the original
        let all: Vec<PathBuf> = g.iter().map(|f| f.0.clone()).collect();
        g.iter().enumerate().map(|(n, (p, m))| {
            let mut i = file_item("duplicate", p, m);
            i.what = "Another file has exactly the same contents.".into();
            i.rebuild = "One copy always stays.".into();
            i.set = Some(h.clone());
            i.copies = all.iter().filter(|c| *c != p).cloned().collect();
            if n == 0 {
                i.note = Some("Oldest copy".into());
            }
            i
        }).collect::<Vec<_>>()
    }).collect()
}

/// Hard links are one file under several names, so they aren't duplicates.
fn distinct_files(g: Vec<(PathBuf, std::fs::Metadata)>) -> Vec<(PathBuf, std::fs::Metadata)> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let mut seen = std::collections::HashSet::new();
        return g.into_iter().filter(|(_, m)| seen.insert((m.dev(), m.ino()))).collect();
    }
    #[cfg(not(unix))]
    g
}
