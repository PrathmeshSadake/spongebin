//! Finds rebuildable folders inside code projects: node_modules, target, dist and so on.
use crate::{paths, size, sys, Item, Safety, DAY};
use rayon::prelude::*;
use std::path::{Path, PathBuf};

struct Kind {
    dir: &'static str,
    /// One of these must sit next to the folder, which is what makes it a build product
    /// rather than a folder that happens to share the name.
    beside: &'static [&'static str],
    owner: &'static str,
    rebuild: &'static str,
    /// Generic names such as "dist" also need Git to confirm nothing in them is tracked.
    generic: bool,
}

const JS: &[&str] = &["package.json"];
const KINDS: &[Kind] = &[
    Kind { dir: "node_modules", beside: JS, owner: "Node.js", rebuild: "Run npm, pnpm, yarn or bun install in the project to get it back.", generic: false },
    Kind { dir: ".next", beside: JS, owner: "Next.js", rebuild: "Rebuilt by the next dev or build run.", generic: false },
    Kind { dir: ".nuxt", beside: JS, owner: "Nuxt", rebuild: "Rebuilt by the next dev or build run.", generic: false },
    Kind { dir: ".svelte-kit", beside: JS, owner: "SvelteKit", rebuild: "Rebuilt by the next dev or build run.", generic: false },
    Kind { dir: ".turbo", beside: JS, owner: "Turborepo", rebuild: "Rebuilt by the next build.", generic: false },
    Kind { dir: ".parcel-cache", beside: JS, owner: "Parcel", rebuild: "Rebuilt by the next build.", generic: false },
    Kind { dir: ".angular", beside: JS, owner: "Angular", rebuild: "Rebuilt by the next build.", generic: false },
    Kind { dir: "dist", beside: &["package.json", "pyproject.toml", "setup.py"], owner: "Build output", rebuild: "Run the project's build again.", generic: true },
    Kind { dir: "build", beside: &["package.json", "build.gradle", "build.gradle.kts", "pubspec.yaml", "setup.py"], owner: "Build output", rebuild: "Run the project's build again.", generic: true },
    Kind { dir: "out", beside: &["next.config.js", "next.config.mjs", "next.config.ts"], owner: "Build output", rebuild: "Run the project's build again.", generic: true },
    Kind { dir: "target", beside: &["Cargo.toml", "pom.xml"], owner: "Rust or Maven", rebuild: "The next build compiles everything again.", generic: false },
    Kind { dir: ".build", beside: &["Package.swift"], owner: "Swift", rebuild: "The next build compiles everything again.", generic: false },
    Kind { dir: ".gradle", beside: &["build.gradle", "build.gradle.kts", "settings.gradle", "settings.gradle.kts"], owner: "Gradle", rebuild: "Rebuilt by the next build.", generic: false },
    Kind { dir: "Pods", beside: &["Podfile"], owner: "CocoaPods", rebuild: "Run pod install in the project.", generic: true },
    Kind { dir: ".dart_tool", beside: &["pubspec.yaml"], owner: "Dart", rebuild: "Run flutter pub get.", generic: false },
    Kind { dir: ".venv", beside: &[], owner: "Python", rebuild: "Create the environment again and reinstall its packages.", generic: false },
    Kind { dir: "venv", beside: &[], owner: "Python", rebuild: "Create the environment again and reinstall its packages.", generic: false },
    Kind { dir: "__pycache__", beside: &[], owner: "Python", rebuild: "Rebuilt when the code runs.", generic: false },
];

const SKIP_IN_HOME: &[&str] = &["Library", "Applications", "Movies", "Music", "Pictures", "Public", "AppData", "Videos", "go", "OneDrive"];

pub struct Found {
    pub path: PathBuf,
    kind: &'static Kind,
}

pub fn find(roots: &[PathBuf], node_only: bool) -> Vec<Found> {
    // Nested roots would list the same folder twice.
    let mut roots: Vec<&PathBuf> = roots.iter().filter(|r| r.is_dir()).collect();
    roots.sort();
    roots.dedup_by(|b, a| b.starts_with(&*a));
    roots.par_iter().flat_map(|r| walk(r, node_only, 0)).collect()
}

fn walk(dir: &Path, node_only: bool, depth: usize) -> Vec<Found> {
    if depth > 12 || paths::cloud(dir) {
        return vec![];
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return vec![] };
    let at_home = dir == paths::home();
    let (mut found, mut deeper) = (vec![], vec![]);
    for e in rd.flatten() {
        // file_type() doesn't follow links, so linked folders are skipped.
        if !e.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        let path = e.path();
        if let Some(k) = KINDS.iter().find(|k| k.dir == name) {
            if matches(k, dir, &path) {
                if !node_only || k.dir == "node_modules" {
                    found.push(Found { path, kind: k });
                }
                continue;
            }
            if name == "node_modules" {
                continue; // no package.json beside it: not a project we understand
            }
        }
        let skip = name.starts_with('.') || name.ends_with(".app") || paths::is_media_library(&path)
            || (at_home && SKIP_IN_HOME.contains(&name.as_str()));
        if !skip {
            deeper.push(path);
        }
    }
    found.extend(deeper.par_iter().flat_map(|d| walk(d, node_only, depth + 1)).collect::<Vec<_>>());
    found
}

fn matches(k: &Kind, parent: &Path, path: &Path) -> bool {
    match k.dir {
        ".venv" | "venv" => path.join("pyvenv.cfg").is_file(),
        "__pycache__" => true,
        _ => k.beside.iter().any(|f| parent.join(f).is_file()),
    }
}

/// When someone last worked on the project, judged by files that change with work, not by installs.
fn last_activity(project: &Path) -> Option<u64> {
    let mut latest = [".git/index", ".git/HEAD", ".git/logs/HEAD"].iter().filter_map(|f| paths::mtime(&project.join(f))).max();
    for dir in [project.to_path_buf(), project.join("src"), project.join("app")] {
        for c in paths::children(&dir) {
            if KINDS.iter().any(|k| c.ends_with(k.dir)) || c.ends_with(".DS_Store") || c.ends_with(".git") {
                continue;
            }
            latest = latest.max(paths::mtime(&c));
        }
    }
    latest
}

#[derive(PartialEq)]
enum Tracked { Yes, No, Unknown }

fn tracked_by_git(path: &Path) -> Tracked {
    let Some(git) = sys::git() else { return Tracked::Unknown };
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else { return Tracked::Unknown };
    let mut cmd = sys::command(git);
    // fsmonitor is turned off because a repository's own config could otherwise start a program.
    cmd.args(["-c", "core.fsmonitor=false", "-C"]).arg(parent).args(["ls-files", "-z", "--"]).arg(name);
    match sys::run_for(&mut cmd, std::time::Duration::from_secs(20)) {
        Ok(s) if s.is_empty() => Tracked::No,
        Ok(_) => Tracked::Yes,
        Err(_) => Tracked::Unknown,
    }
}

pub fn items(roots: &[PathBuf], node_only: bool) -> Vec<Item> {
    let mut v: Vec<Item> = find(roots, node_only).into_par_iter().map(describe).filter(|i| i.size > 100_000).collect();
    v.sort_by(|a, b| b.size.cmp(&a.size));
    v
}

fn describe(f: Found) -> Item {
    let project = f.path.parent().unwrap_or(&f.path).to_path_buf();
    let is_node = f.kind.dir == "node_modules";
    let label = project.strip_prefix(paths::home()).unwrap_or(&project).display().to_string();
    let mut i = Item::new(if is_node { "node_modules" } else { "project" }, &label, f.path.clone());
    i.owner = f.kind.dir.into();
    i.what = if is_node { "Packages installed for this project.".into() } else { format!("{} files the project can make again.", f.kind.owner) };
    i.rebuild = f.kind.rebuild.into();
    i.size = size::of(&f.path);
    i.modified = last_activity(&project);
    i.safety = Safety::Safe;
    let recent = i.modified.is_none_or(|m| crate::now().saturating_sub(m) < 7 * DAY);
    // Ticking the node_modules box means "all projects", so recent ones stay selected there and
    // only get a note. Other build folders stay unselected while a project is in use.
    i.selected = is_node || !recent;
    if recent {
        i.note = Some("Worked on this week".into());
    }
    match tracked_by_git(&f.path) {
        Tracked::Yes => {
            i.safety = Safety::Review;
            i.selected = false;
            i.note = Some("Some of its files are saved in Git".into());
        }
        Tracked::Unknown if f.kind.generic => {
            i.safety = Safety::Review;
            i.selected = false;
            i.note = Some("Not in a Git project, so check it first".into());
        }
        _ => {}
    }
    i
}
