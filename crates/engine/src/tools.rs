//! Command-line tools: AI assistants with their sessions and settings, Homebrew packages, global npm packages.
use crate::{paths, scan, size, sys, Item, Safety};
use rayon::prelude::*;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tool {
    pub id: String,
    pub name: String,
    pub version: String,
    /// "brew", "npm", "bun", "file", or "gone" when only its data is left
    pub source: &'static str,
    pub ai: bool,
    pub path: PathBuf,
    /// The program itself, without its data.
    pub size: u64,
    pub data_size: u64,
    /// When its data last changed. Only known for AI tools.
    pub last_used: Option<u64>,
    #[serde(skip)]
    package: String,
    #[serde(skip)]
    data: Vec<PathBuf>,
}

struct Ai {
    name: &'static str,
    bins: &'static [&'static str],
    npm: &'static str,
    brew: &'static str,
    data: &'static [&'static str],
}
const fn ai(name: &'static str, bins: &'static [&'static str], npm: &'static str, brew: &'static str, data: &'static [&'static str]) -> Ai {
    Ai { name, bins, npm, brew, data }
}
const AI: &[Ai] = &[
    ai("Claude Code", &["claude"], "@anthropic-ai/claude-code", "claude-code", &["~/.claude", "~/.claude.json"]),
    ai("Codex", &["codex"], "@openai/codex", "codex", &["~/.codex"]),
    ai("Gemini CLI", &["gemini"], "@google/gemini-cli", "gemini-cli", &["~/.gemini"]),
    ai("OpenCode", &["opencode"], "opencode-ai", "opencode", &["~/.local/share/opencode", "~/.config/opencode", "~/.opencode", "~/.cache/opencode"]),
    ai("GitHub Copilot CLI", &["copilot"], "@github/copilot", "copilot-cli", &["~/.copilot"]),
    ai("Cursor Agent", &["cursor-agent"], "", "cursor-cli", &["~/.local/share/cursor-agent"]),
    ai("Qwen Code", &["qwen"], "@qwen-code/qwen-code", "qwen-code", &["~/.qwen"]),
    ai("Amp", &["amp"], "@sourcegraph/amp", "amp", &["~/.config/amp", "~/.local/share/amp"]),
    ai("Crush", &["crush"], "@charmland/crush", "crush", &["~/.local/share/crush", "~/.config/crush"]),
    ai("Droid", &["droid"], "droid", "droid", &["~/.factory"]),
    ai("Kilo Code", &["kilocode", "kilo"], "@kilocode/cli", "", &["~/.kilocode"]),
    ai("Cline", &["cline"], "cline", "", &["~/.cline"]),
    ai("Auggie", &["auggie"], "@augmentcode/auggie", "", &["~/.augment"]),
    ai("Aider", &["aider"], "", "aider", &["~/.aider"]),
    ai("Goose", &["goose"], "", "block-goose-cli", &["~/.config/goose", "~/.local/share/goose"]),
    ai("Kiro CLI", &["kiro-cli"], "", "kiro-cli", &["~/.kiro"]),
    ai("Grok CLI", &["grok"], "@vibe-kit/grok-cli", "", &["~/.grok"]),
    ai("OpenClaw", &["openclaw"], "openclaw", "", &["~/.openclaw", "~/.moltbot"]),
    ai("Pi", &["pi"], "@mariozechner/pi-coding-agent", "", &["~/.pi"]),
    ai("Continue CLI", &["cn"], "@continuedev/cli", "", &["~/.continue"]),
    ai("CodeBuddy", &["codebuddy"], "@tencent-ai/codebuddy-code", "", &["~/.codebuddy"]),
    ai("OpenHands", &["openhands"], "", "", &["~/.openhands"]),
    ai("Mux", &["mux"], "mux", "", &["~/.mux"]),
];

fn bin_dirs() -> Vec<PathBuf> {
    let h = paths::home();
    let mut v: Vec<PathBuf> = [".local/bin", ".bun/bin", ".opencode/bin", ".cargo/bin", "bin"].iter().map(|d| h.join(d)).collect();
    if !cfg!(windows) {
        v.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    }
    v
}

/// Folders that hold globally installed npm packages.
fn npm_roots() -> Vec<PathBuf> {
    let h = paths::home();
    let mut v = vec![h.join(".npm-global/lib/node_modules"), "/opt/homebrew/lib/node_modules".into(), "/usr/local/lib/node_modules".into()];
    v.extend(paths::children(&h.join(".nvm/versions/node")).into_iter().map(|p| p.join("lib/node_modules")));
    if let Some(r) = std::env::var_os("APPDATA") {
        v.push(PathBuf::from(r).join("npm/node_modules"));
    }
    v.push(h.join(".bun/install/global/node_modules"));
    v.retain(|p| p.is_dir());
    v
}

fn is_bun(root: &Path) -> bool {
    root.components().any(|c| c.as_os_str() == ".bun")
}

fn npm_version(dir: &Path) -> Option<String> {
    let j: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("package.json")).ok()?).ok()?;
    Some(j["version"].as_str()?.to_string())
}

/// (package, folder) for packages installed on purpose. Bun keeps dependencies in the same folder,
/// so only the ones its package.json names count.
fn npm_packages() -> Vec<(String, PathBuf)> {
    let mut v = vec![];
    for root in npm_roots() {
        if is_bun(&root) {
            let j: serde_json::Value = std::fs::read(root.with_file_name("package.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
            v.extend(j["dependencies"].as_object().into_iter().flatten().map(|(k, _)| (k.clone(), root.join(k))).filter(|p| p.1.is_dir()));
            continue;
        }
        for p in paths::children(&root) {
            let n = paths::file_name(&p);
            if n.starts_with('@') {
                v.extend(paths::children(&p).into_iter().map(|c| (format!("{n}/{}", paths::file_name(&c)), c)));
            } else if !n.starts_with('.') && !["npm", "corepack"].contains(&n.as_str()) {
                v.push((n, p));
            }
        }
    }
    v
}

/// (name, folder, is a cask) for Homebrew packages nothing else depends on.
fn brew_packages() -> Vec<(String, PathBuf)> {
    let Some(brew) = sys::find_tool("brew") else { return vec![] };
    let Ok(prefix) = sys::run(&brew, &["--prefix"]) else { return vec![] };
    let prefix = PathBuf::from(prefix.trim());
    let mut v: Vec<(String, PathBuf)> = sys::run(&brew, &["leaves"]).unwrap_or_default().lines()
        .map(|l| l.rsplit('/').next().unwrap_or(l).to_string()).map(|n| (n.clone(), prefix.join("Cellar").join(n))).collect();
    // Casks are mostly windowed apps, which the Apps page covers. Keep the AI command-line ones.
    v.extend(AI.iter().filter(|a| !a.brew.is_empty()).map(|a| (a.brew.to_string(), prefix.join("Caskroom").join(a.brew))));
    v.retain(|p| p.1.is_dir());
    v
}

pub fn list() -> Vec<Tool> {
    let (npm, brew) = rayon::join(npm_packages, brew_packages);
    let mut v: Vec<Tool> = AI.par_iter().flat_map(|a| {
        let data: Vec<PathBuf> = a.data.iter().filter_map(|d| paths::expand(d)).filter(|p| p.exists()).collect();
        let last_used = data.iter().filter_map(|d| scan::newest(d, 2)).max();
        let data_size = data.iter().map(|d| size::of(d)).sum();
        let make = |source, package: &str, path: PathBuf, version: String, size| Tool {
            id: crate::id_for("tool", &path), name: a.name.into(), version, source, ai: true, path, size,
            data_size, last_used, package: package.into(), data: data.clone(),
        };
        let mut found: Vec<Tool> = npm.iter().filter(|p| p.0 == a.npm)
            .map(|(n, p)| make(if is_bun(p) { "bun" } else { "npm" }, n, p.clone(), npm_version(p).unwrap_or_default(), size::of(p))).collect();
        found.extend(brew.iter().filter(|p| p.0 == a.brew).map(|(n, p)| make("brew", n, p.clone(), brew_version(p), size::of(p))));
        if found.is_empty() {
            let bin = a.bins.iter().flat_map(|b| bin_dirs().into_iter().chain(data.iter().map(|d| d.join("bin"))).map(|d| d.join(b)).collect::<Vec<_>>())
                .find(|p| p.canonicalize().is_ok_and(|r| r.is_file() && !r.components().any(|c| ["node_modules", "Cellar", "Caskroom"].iter().any(|x| c.as_os_str() == *x)) && !r.to_string_lossy().contains(".app/")));
            match bin {
                Some(p) => { let s = p.canonicalize().map(|r| size::of(&r)).unwrap_or(0); found.push(make("file", "", p, String::new(), s)) }
                // Fresh data means something still uses it, even if the program wasn't found.
                None if data_size > 1_000_000 && last_used.is_some_and(|t| crate::now().saturating_sub(t) > 30 * crate::DAY) => found.push(make("gone", "", data[0].clone(), String::new(), 0)),
                None => {}
            }
        }
        found
    }).collect();
    let known = |n: &str| AI.iter().any(|a| a.npm == n || a.brew == n);
    let plain = |source, name: &String, path: &PathBuf, version| Tool {
        id: crate::id_for("tool", path), name: name.clone(), version, source, ai: false, size: size::of(path), path: path.clone(),
        data_size: 0, last_used: None, package: name.clone(), data: vec![],
    };
    v.extend(npm.par_iter().filter(|p| !known(&p.0)).map(|(n, p)| plain(if is_bun(p) { "bun" } else { "npm" }, n, p, npm_version(p).unwrap_or_default())).collect::<Vec<_>>());
    v.extend(brew.par_iter().filter(|p| !known(&p.0)).map(|(n, p)| plain("brew", n, p, brew_version(p))).collect::<Vec<_>>());
    v.sort_by_key(|t| std::cmp::Reverse(t.size + t.data_size));
    v
}

fn brew_version(dir: &Path) -> String {
    paths::children(dir).iter().map(|p| paths::file_name(p)).filter(|n| !n.starts_with('.')).max().unwrap_or_default()
}

/// What goes with the tool: its program, when no package manager owns it, and its data.
pub fn parts(t: &Tool) -> Vec<Item> {
    let mut v = vec![];
    if t.source == "file" {
        let mut files = vec![t.path.clone()];
        files.extend(t.path.canonicalize().ok().filter(|r| *r != t.path));
        for p in files {
            let mut i = Item::new("tool", &paths::file_name(&p), p.clone());
            i.what = "The program".into();
            i.size = if p == t.path && files_is_link(&p) { 0 } else { size::of(&p) };
            i.safety = Safety::Safe;
            i.selected = true;
            v.push(i);
        }
    }
    for p in &t.data {
        let mut i = Item::new("tool", &paths::file_name(p), p.clone());
        i.what = "Sessions, settings and sign-in".into();
        i.rebuild = "Past sessions can't be resumed, and you sign in again if you reinstall it.".into();
        i.size = size::of(p);
        i.modified = scan::newest(p, 2);
        v.push(i);
    }
    v
}

fn files_is_link(p: &Path) -> bool {
    p.symlink_metadata().is_ok_and(|m| m.is_symlink())
}

/// Removes a package through the manager that installed it.
pub fn uninstall(t: &Tool) -> Result<(), String> {
    let name = t.package.as_str();
    if !matches!(t.source, "brew" | "npm" | "bun") {
        return Ok(()); // its files are removed as items
    }
    if name.is_empty() || name.starts_with('-') || !name.chars().all(|c| c.is_ascii_alphanumeric() || "@/._-+".contains(c)) {
        return Err("Unexpected package name".into());
    }
    match t.source {
        "brew" => sys::run(sys::find_tool("brew").ok_or("Homebrew wasn't found")?, &["uninstall", name]).map(drop),
        "bun" => {
            let bun = paths::home().join(".bun/bin").join(if cfg!(windows) { "bun.exe" } else { "bun" });
            sys::run(bun, &["remove", "-g", name]).map(drop)
        }
        _ if cfg!(windows) => sys::run("cmd", &["/C", "npm", "uninstall", "-g", name]).map(drop),
        _ => {
            // .../<prefix>/lib/node_modules/<package>: use the npm that belongs to the same prefix.
            let prefix = t.path.ancestors().find(|p| p.join("lib/node_modules").is_dir() && t.path.starts_with(p.join("lib/node_modules"))).ok_or("Its npm folder wasn't found")?;
            let npm = Some(prefix.join("bin/npm")).filter(|p| p.is_file()).or_else(|| sys::find_tool("npm")).ok_or("npm wasn't found")?;
            let path = format!("{}:{}", npm.parent().unwrap_or(prefix).display(), "/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin");
            let mut c = sys::command(npm);
            c.env("PATH", path).args(["uninstall", "-g", "--prefix"]).arg(prefix).arg(name);
            sys::run_for(&mut c, std::time::Duration::from_secs(180)).map(drop)
        }
    }
}

/// Whether a working copy made by an AI tool holds anything that exists nowhere else.
pub fn worktree_state(dir: &Path) -> Result<(), String> {
    let git = sys::git().ok_or("Git isn't available to check it")?;
    let repo = std::iter::once(dir.to_path_buf()).chain(paths::children(dir)).find(|p| p.join(".git").exists()).ok_or("Not a Git working copy")?;
    let run = |args: &[&str]| {
        let mut c = sys::command(git);
        c.args(["-c", "core.fsmonitor=false", "-C"]).arg(&repo).args(args);
        sys::run_for(&mut c, std::time::Duration::from_secs(15))
    };
    if !run(&["status", "--porcelain"]).map_err(|_| "Git couldn't check it")?.trim().is_empty() {
        return Err("Has uncommitted changes".into());
    }
    let refs = run(&["for-each-ref", "--contains", "HEAD", "--format=%(refname)"]).map_err(|_| "Git couldn't check it")?;
    if refs.trim().is_empty() { Err("Has commits on no branch".into()) } else { Ok(()) }
}
