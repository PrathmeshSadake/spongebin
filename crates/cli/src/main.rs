use engine::{analyze, brand, clean, history, optimize, paths, projects, scan, settings, status, Item};
use std::path::PathBuf;
use std::process::ExitCode;

fn size(n: u64) -> String {
    let (mut v, mut u) = (n as f64, 0);
    while v >= 1000.0 && u < 4 {
        v /= 1000.0;
        u += 1;
    }
    format!("{v:.*} {}", (u > 1) as usize, ["B", "KB", "MB", "GB", "TB"][u])
}

fn help() {
    let b = brand::get();
    let s = format!("{}-cli", b.slug);
    println!("{} {} command line

  {s} scan  [--node-modules] [--json]        List what can be cleaned
  {s} clean [--node-modules] [--group NAME]  Show what would be removed
            [--yes] [--permanent] [--json]   --yes removes it, to the Trash unless --permanent
  {s} purge [--all] [--yes] [--permanent]    node_modules in every project; --all adds dist, target, venv ...
  {s} analyze [PATH] [--json]                Biggest folders
  {s} status [--json]                        Live readings
  {s} optimize [TASK ...]                    List maintenance tasks, or run the ones named
  {s} history [--json]                       What was removed
  {s} undo RUN                               Put a cleanup back from the Trash

Nothing is removed without --yes. Exit codes: 0 done, 1 error, 2 some items couldn't be removed.", b.name, b.version);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |f: &str| args.iter().any(|a| a == f);
    let value = |f: &str| args.iter().position(|a| a == f).and_then(|i| args.get(i + 1)).cloned();
    let words: Vec<&String> = args.iter().skip(1).filter(|a| !a.starts_with('-')).collect();
    match run(args.first().map(String::as_str).unwrap_or("help"), &flag, &value, &words) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run(cmd: &str, flag: &dyn Fn(&str) -> bool, value: &dyn Fn(&str) -> Option<String>, words: &[&String]) -> Result<ExitCode, String> {
    let json = flag("--json");
    let set = settings::load()?;
    match cmd {
        "scan" | "clean" | "purge" => {
            let mut items = if cmd == "purge" {
                scan::finish(projects::items(&set.project_roots, !flag("--all")), &set)
            } else {
                scan::clean(&set, flag("--node-modules"), |_, _| {})
            };
            if let Some(g) = value("--group") {
                items.retain(|i| i.group == g);
            }
            if cmd == "scan" {
                print_items(&items, json);
                return Ok(ExitCode::SUCCESS);
            }
            items.retain(|i| i.selected);
            let dry = !flag("--yes") || flag("--dry-run");
            let rep = clean::remove(&items, flag("--permanent"), dry, |_, _, _| {})?;
            if json {
                println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            } else {
                rep.paths.iter().for_each(|p| println!("{}", p.display()));
                rep.problems.iter().for_each(|p| eprintln!("kept {}: {}", p.path.display(), p.reason));
                match (dry, rep.permanent) {
                    (true, _) => println!("\nWould remove {} in {} paths. Add --yes to do it.", size(rep.freed), rep.paths.len()),
                    (_, true) => println!("\nFreed {}.", size(rep.freed)),
                    _ => println!("\nMoved {} to the Trash. Empty it to free the space. Undo: undo {}", size(rep.freed), rep.run),
                }
            }
            Ok(if rep.problems.is_empty() || dry { ExitCode::SUCCESS } else { ExitCode::from(2) })
        }
        "analyze" => {
            let root = words.first().map(PathBuf::from).unwrap_or_else(paths::home).canonicalize().map_err(|e| e.to_string())?;
            let map = analyze::Map::scan(&root, &Default::default());
            let list = map.list(&root)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&list).unwrap());
            } else {
                println!("{:>10}  {}", size(map.total()), root.display());
                list.iter().take(30).for_each(|n| println!("{:>10}  {}", size(n.size), n.name));
            }
            Ok(ExitCode::SUCCESS)
        }
        "status" => {
            let mut m = status::Monitor::default();
            std::thread::sleep(std::time::Duration::from_millis(600));
            let s = m.sample(&[]);
            if json {
                println!("{}", serde_json::to_string_pretty(&s).unwrap());
            } else {
                println!("CPU     {:.0}%\nMemory  {} of {}\nDisk    {} free of {}", s.cpu, size(s.memory_used), size(s.memory_total), size(s.disk_free), size(s.disk_total));
            }
            Ok(ExitCode::SUCCESS)
        }
        "optimize" => {
            if words.is_empty() {
                for t in optimize::tasks() {
                    println!("{:<16} {}{}", t.id, t.name, t.skip.map(|s| format!(" ({s})")).unwrap_or_default());
                }
                return Ok(ExitCode::SUCCESS);
            }
            let ids: Vec<String> = words.iter().map(|w| w.to_string()).collect();
            let out = optimize::run(&ids, |o| println!("{:<16} {}", o.id, o.message));
            Ok(if out.len() == ids.len() && out.iter().all(|o| o.ok) { ExitCode::SUCCESS } else { ExitCode::from(2) })
        }
        "history" => {
            let h = history::load(200);
            if json {
                println!("{}", serde_json::to_string_pretty(&h).unwrap());
            } else {
                h.iter().for_each(|e| println!("{}  {:<7} {:>9}  {}{}", e.run, e.action, size(e.size), e.path.display(), if e.restored { "  (put back)" } else { "" }));
            }
            Ok(ExitCode::SUCCESS)
        }
        "undo" => {
            let u = history::undo(words.first().ok_or("Name the run to undo. See: history")?)?;
            println!("Put back {} items.", u.restored);
            u.failed.iter().for_each(|(p, e)| eprintln!("{}: {e}", p.display()));
            Ok(if u.failed.is_empty() { ExitCode::SUCCESS } else { ExitCode::from(2) })
        }
        "help" | "--help" | "-h" => {
            help();
            Ok(ExitCode::SUCCESS)
        }
        other => Err(format!("Unknown command: {other}. Try: help")),
    }
}

fn print_items(items: &[Item], json: bool) {
    if json {
        println!("{}", serde_json::to_string_pretty(items).unwrap());
        return;
    }
    let mut groups: Vec<&str> = vec![];
    items.iter().for_each(|i| if !groups.contains(&i.group.as_str()) { groups.push(&i.group) });
    for g in groups {
        println!("\n{g}");
        for i in items.iter().filter(|i| i.group == g) {
            println!("  {} {:>9}  {}{}", if i.selected { "[x]" } else { "[ ]" }, size(i.size), i.name, i.note.as_ref().map(|n| format!("  ({n})")).unwrap_or_default());
        }
    }
    println!("\nSelected: {}", size(items.iter().filter(|i| i.selected).map(|i| i.size).sum()));
}
