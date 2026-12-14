//! Small wrappers around system commands. Arguments are always passed as a list, never as a shell string.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

pub fn command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // no console window
    }
    c.stdin(Stdio::null());
    c
}

/// Runs a command and returns stdout, or a readable error.
pub fn run(program: impl AsRef<std::ffi::OsStr>, args: &[&str]) -> Result<String, String> {
    run_for(command(program).args(args), Duration::from_secs(600))
}

pub fn run_for(cmd: &mut Command, limit: Duration) -> Result<String, String> {
    use std::io::Read;
    let mut child = cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("Couldn't start: {e}"))?;
    // Drain both pipes on threads so a chatty child can't block on a full pipe.
    let mut out = child.stdout.take().unwrap();
    let mut err = child.stderr.take().unwrap();
    let o = std::thread::spawn(move || { let mut b = vec![]; let _ = out.read_to_end(&mut b); b });
    let e = std::thread::spawn(move || { let mut b = vec![]; let _ = err.read_to_end(&mut b); b });
    let start = Instant::now();
    let status = loop {
        match child.try_wait().map_err(|e| e.to_string())? {
            Some(s) => break s,
            None if start.elapsed() > limit => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Took too long and was stopped".into());
            }
            None => std::thread::sleep(Duration::from_millis(15)),
        }
    };
    let out = String::from_utf8_lossy(&o.join().unwrap_or_default()).into_owned();
    if status.success() {
        return Ok(out);
    }
    let err = String::from_utf8_lossy(&e.join().unwrap_or_default()).trim().to_string();
    Err(if err.is_empty() { format!("Stopped with {status}") } else { err })
}

/// Finds a tool by name. Apps opened from Finder don't inherit the shell's PATH.
pub fn find_tool(name: &str) -> Option<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    if !cfg!(windows) {
        dirs.extend(["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin", "/bin", "/usr/sbin"].map(PathBuf::from));
    }
    let file = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
    dirs.into_iter().map(|d| d.join(&file)).find(|p| p.is_file())
}

/// On a Mac without developer tools, /usr/bin/git opens an installer dialog. Avoid that.
pub fn git() -> Option<&'static PathBuf> {
    static G: OnceLock<Option<PathBuf>> = OnceLock::new();
    G.get_or_init(|| {
        let g = find_tool("git")?;
        if cfg!(target_os = "macos") && g == Path::new("/usr/bin/git") && run("/usr/bin/xcode-select", &["-p"]).is_err() {
            return None;
        }
        Some(g)
    })
    .as_ref()
}

#[cfg(target_os = "macos")]
pub fn full_disk_access() -> bool {
    use std::sync::atomic::{AtomicU64, Ordering};
    static CACHE: AtomicU64 = AtomicU64::new(0); // (seconds << 1) | granted
    let now = crate::now();
    let c = CACHE.load(Ordering::Relaxed);
    if c != 0 && now.saturating_sub(c >> 1) < 3 {
        return c & 1 == 1;
    }
    let ok = std::fs::File::open(crate::paths::home().join("Library/Application Support/com.apple.TCC/TCC.db")).is_ok();
    CACHE.store((now << 1) | ok as u64, Ordering::Relaxed);
    ok
}
#[cfg(not(target_os = "macos"))]
pub fn full_disk_access() -> bool {
    true
}

/// Runs fixed shell commands as administrator behind one system password prompt.
/// Callers must only pass constants or values that went through `plain_token`.
pub fn run_admin(script: &str) -> Result<String, String> {
    if cfg!(target_os = "macos") {
        let r = run("/usr/bin/osascript", &["-e", "on run argv", "-e", "do shell script (item 1 of argv) with administrator privileges", "-e", "end run", script]);
        r.map_err(|e| if e.contains("-128") { "You cancelled the password prompt".into() } else { e })
    } else {
        let inner = script.replace('\'', "''");
        run("powershell", &["-NoProfile", "-Command", &format!("Start-Process cmd -Verb RunAs -Wait -WindowStyle Hidden -ArgumentList '/C {inner}'")])
    }
}

/// True for names that are safe inside a command: letters, digits and . _ - @ only.
pub fn plain_token(s: &str) -> bool {
    !s.is_empty() && !s.starts_with('-') && s.chars().all(|c| c.is_ascii_alphanumeric() || "._-@".contains(c))
}

pub fn reveal(p: &Path) -> Result<(), String> {
    if !p.exists() {
        return Err("It no longer exists".into());
    }
    if cfg!(target_os = "macos") {
        run_for(command("/usr/bin/open").arg("-R").arg(p), Duration::from_secs(10)).map(drop)
    } else {
        // explorer returns a non-zero code even when it works
        command("explorer").arg(format!("/select,{}", p.display())).spawn().map(drop).map_err(|e| e.to_string())
    }
}

pub fn running_processes() -> std::collections::HashSet<String> {
    let mut s = sysinfo::System::new();
    s.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    s.processes().values().map(|p| p.name().to_string_lossy().trim_end_matches(".exe").to_lowercase()).collect()
}
