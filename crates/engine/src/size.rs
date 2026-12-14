//! Disk usage. Counts allocated blocks, not file length, and only counts hard-linked files
//! when every link is inside the folder, because removing some of the links frees nothing.
use rayon::prelude::*;
use std::collections::HashMap;
use std::fs::Metadata;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[cfg(unix)]
pub fn allocated(m: &Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    m.blocks() * 512
}
#[cfg(not(unix))]
pub fn allocated(m: &Metadata) -> u64 {
    m.len()
}

#[cfg(unix)]
fn link_key(m: &Metadata) -> Option<((u64, u64), u64)> {
    use std::os::unix::fs::MetadataExt;
    (m.nlink() > 1).then(|| ((m.dev(), m.ino()), m.nlink()))
}
#[cfg(not(unix))]
fn link_key(_: &Metadata) -> Option<((u64, u64), u64)> {
    None
}

#[cfg(unix)]
fn device(m: &Metadata) -> u64 {
    use std::os::unix::fs::MetadataExt;
    m.dev()
}
#[cfg(not(unix))]
fn device(_: &Metadata) -> u64 {
    0
}

type Links = Mutex<HashMap<(u64, u64), (u64, u64, u64)>>;

/// Freed space if `p` were removed.
pub fn of(p: &Path) -> u64 {
    let Ok(m) = std::fs::symlink_metadata(p) else { return 0 };
    if !m.is_dir() {
        return if link_key(&m).is_some() { 0 } else { allocated(&m) };
    }
    let links: Links = Mutex::new(HashMap::new());
    let plain = walk(p, device(&m), &links);
    let linked: u64 = links.into_inner().unwrap().values().filter(|(seen, total, _)| seen >= total).map(|v| v.2).sum();
    plain + linked
}

fn walk(dir: &Path, dev: u64, links: &Links) -> u64 {
    let Ok(rd) = std::fs::read_dir(dir) else { return 0 };
    let mut total = 0;
    let mut dirs: Vec<PathBuf> = vec![];
    for e in rd.flatten() {
        let Ok(m) = e.metadata() else { continue };
        if m.is_dir() {
            if device(&m) == dev {
                dirs.push(e.path());
            }
        } else if let Some((k, n)) = link_key(&m) {
            links.lock().unwrap().entry(k).or_insert((0, n, allocated(&m))).0 += 1;
        } else {
            total += allocated(&m);
        }
    }
    total + dirs.par_iter().map(|d| walk(d, dev, links)).sum::<u64>()
}
