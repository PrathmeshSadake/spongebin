#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use engine::{analyze, apps, brand, clean, history, network, optimize, paths, projects, rules, scan, schedule, sensors, settings, startup, status, sys, tools, updates, Item};
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::{AppHandle, Emitter, Manager, State};

/// The window only ever sends back ids. What an id stands for is kept here, so nothing in the
/// page can name a path to delete.
#[derive(Default)]
struct Store {
    items: Mutex<HashMap<String, Item>>,
    apps: Mutex<HashMap<String, apps::App>>,
    tools: Mutex<HashMap<String, tools::Tool>>,
    map: Mutex<analyze::Map>,
    monitor: Mutex<Option<status::Monitor>>,
    /// One removal at a time.
    busy: Mutex<()>,
}

impl Store {
    fn keep(&self, items: &[Item]) {
        self.items.lock().unwrap().extend(items.iter().map(|i| (i.id.clone(), i.clone())));
    }
    fn pick(&self, ids: &[String]) -> Result<Vec<Item>, String> {
        let m = self.items.lock().unwrap();
        ids.iter().map(|id| m.get(id).cloned().ok_or_else(|| "The list is out of date. Scan again.".to_string())).collect()
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Overview {
    brand: &'static brand::Brand,
    platform: &'static str,
    disk_free: u64,
    disk_total: u64,
    full_disk_access: bool,
    home: PathBuf,
    trash: Option<u64>,
    rule_count: usize,
    scan_now: bool,
}

#[tauri::command(async)]
fn overview() -> Overview {
    let (disk_free, disk_total) = status::disk();
    Overview {
        brand: brand::get(),
        platform: std::env::consts::OS,
        disk_free, disk_total,
        full_disk_access: sys::full_disk_access(),
        home: paths::home(),
        trash: clean::trash_size(),
        rule_count: rules::all().len(),
        scan_now: std::env::args().any(|a| a == "--scan"),
    }
}

#[tauri::command(async)]
fn get_settings() -> Result<settings::Settings, String> {
    settings::load()
}

#[tauri::command(async)]
fn save_settings(new: settings::Settings) -> Result<(), String> {
    let old = settings::load()?;
    if new.schedule != old.schedule {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        schedule::set(&new.schedule, &exe)?;
    }
    settings::save(&new)
}

#[derive(Serialize, Clone)]
struct Batch<'a> {
    group: &'a str,
    items: &'a [Item],
}

#[tauri::command(async)]
fn scan_clean(app: AppHandle, store: State<Store>, node_modules: bool) -> Result<(), String> {
    let set = settings::load()?;
    scan::clean(&set, node_modules, |group, items| {
        store.keep(items);
        let _ = app.emit("scan", Batch { group, items });
    });
    Ok(())
}

#[tauri::command(async)]
fn scan_projects(store: State<Store>, node_only: bool) -> Result<Vec<Item>, String> {
    let set = settings::load()?;
    let v = scan::finish(projects::items(&set.project_roots, node_only), &set);
    store.keep(&v);
    Ok(v)
}

#[tauri::command(async)]
fn scan_files(store: State<Store>, duplicates: bool) -> Result<Vec<Item>, String> {
    let set = settings::load()?;
    let v = if duplicates { analyze::duplicates(1_000_000) } else { analyze::large_files(50_000_000) };
    // Not sorted again here: duplicates stay next to their copies.
    let v: Vec<Item> = v.into_iter().filter(|i| engine::guard::check(&i.paths[0], &set).is_ok()).collect();
    store.keep(&v);
    Ok(v)
}

#[derive(Serialize, Clone)]
struct Progress {
    done: usize,
    total: usize,
    name: String,
}

#[tauri::command(async)]
fn remove(app: AppHandle, store: State<Store>, ids: Vec<String>, permanent: bool, dry_run: bool) -> Result<clean::Report, String> {
    let _one = store.busy.try_lock().map_err(|_| "Another cleanup is still running")?;
    let items = store.pick(&ids)?;
    let rep = clean::remove(&items, permanent, dry_run, |done, total, name| {
        if !dry_run {
            let _ = app.emit("removing", Progress { done, total, name: name.into() });
        }
    })?;
    if !dry_run {
        let mut m = store.items.lock().unwrap();
        rep.cleaned_ids.iter().for_each(|id| { m.remove(id); });
        let mut map = store.map.lock().unwrap();
        for i in items.iter().filter(|i| rep.cleaned_ids.contains(&i.id) && !i.contents_only) {
            i.paths.iter().for_each(|p| map.forget(p, i.size));
        }
    }
    Ok(rep)
}

#[tauri::command(async)]
fn empty_trash(store: State<Store>) -> Result<u64, String> {
    let _one = store.busy.try_lock().map_err(|_| "Another cleanup is still running")?;
    clean::empty_trash()
}

#[tauri::command(async)]
fn get_history() -> Vec<history::Entry> {
    history::load(1000)
}

#[tauri::command(async)]
fn undo(run: String) -> Result<history::Undo, String> {
    history::undo(&run)
}

#[tauri::command(async)]
fn reveal(path: PathBuf) -> Result<(), String> {
    sys::reveal(&path)
}

#[tauri::command(async)]
fn list_apps(store: State<Store>) -> Vec<apps::App> {
    let mut v = apps::list();
    apps::compare(&mut v);
    *store.apps.lock().unwrap() = v.iter().map(|a| (a.id.clone(), a.clone())).collect();
    v
}

fn find_app(store: &Store, id: &str) -> Result<apps::App, String> {
    store.apps.lock().unwrap().get(id).cloned().ok_or_else(|| "This app is no longer in the list".into())
}

#[tauri::command(async)]
fn app_icon(store: State<Store>, id: String) -> Option<String> {
    apps::icon(&find_app(&store, &id).ok()?.path)
}

#[tauri::command(async)]
fn app_parts(store: State<Store>, id: String) -> Result<Vec<Item>, String> {
    let app = find_app(&store, &id)?;
    let mut v = apps::parts(&app);
    if sys::running_processes().contains(&app.name.to_lowercase()) {
        if let Some(first) = v.first_mut() {
            first.note = Some(format!("{} is open. Quit it first.", app.name));
        }
    }
    store.keep(&v);
    Ok(v)
}

#[tauri::command(async)]
fn run_uninstaller(store: State<Store>, id: String) -> Result<(), String> {
    apps::run_uninstaller(&find_app(&store, &id)?)
}

#[tauri::command(async)]
fn check_updates() -> Result<Vec<updates::Update>, String> {
    updates::check()
}

#[tauri::command(async)]
fn install_update(id: String, source: String) -> Result<(), String> {
    updates::install(&id, &source)
}

#[tauri::command(async)]
fn list_startup() -> Vec<startup::Entry> {
    startup::list()
}

#[tauri::command(async)]
fn set_startup(id: String, on: bool) -> Result<(), String> {
    startup::set_enabled(&id, on)
}

#[tauri::command(async)]
fn remove_startup(id: String) -> Result<(), String> {
    startup::remove(&id)
}

#[tauri::command(async)]
fn list_tasks() -> Vec<optimize::Task> {
    optimize::tasks()
}

#[tauri::command(async)]
fn run_tasks(app: AppHandle, ids: Vec<String>) -> Vec<optimize::Outcome> {
    optimize::run(&ids, |o| { let _ = app.emit("task", serde_json::json!({ "id": o.id, "ok": o.ok, "message": o.message })); })
}

#[tauri::command(async)]
fn list_snapshots() -> Vec<String> {
    optimize::snapshots()
}

#[tauri::command(async)]
fn delete_snapshots(dates: Vec<String>) -> Result<(), String> {
    optimize::delete_snapshots(&dates)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MapInfo {
    root: PathBuf,
    total: u64,
    previous_time: Option<u64>,
    nodes: Vec<analyze::Node>,
}

#[tauri::command(async)]
fn map_scan(app: AppHandle, store: State<Store>, root: Option<PathBuf>) -> Result<MapInfo, String> {
    let root = root.unwrap_or_else(paths::home);
    if !root.is_dir() {
        return Err("This folder doesn't exist".into());
    }
    let count = Arc::new(AtomicU64::new(0));
    let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let ticker = { let (c, d) = (count.clone(), done.clone()); std::thread::spawn(move || while !d.load(Ordering::Relaxed) {
        let _ = app.emit("map", c.load(Ordering::Relaxed));
        std::thread::sleep(std::time::Duration::from_millis(150));
    }) };
    let map = analyze::Map::scan(&root, &count);
    done.store(true, Ordering::Relaxed);
    let _ = ticker.join();
    let info = MapInfo { nodes: map.list(&root)?, total: map.total(), previous_time: map.previous_time, root };
    *store.map.lock().unwrap() = map;
    Ok(info)
}

#[tauri::command(async)]
fn map_list(store: State<Store>, path: PathBuf) -> Result<Vec<analyze::Node>, String> {
    store.map.lock().unwrap().list(&path)
}

/// Turns paths picked in the disk map into items. They must be inside the folder that was scanned,
/// and the guard still has the last word.
#[tauri::command(async)]
fn map_pick(store: State<Store>, nodes: Vec<PathBuf>) -> Result<Vec<Item>, String> {
    let set = settings::load()?;
    let root = store.map.lock().unwrap().root.clone();
    let mut v = vec![];
    for p in nodes {
        if !p.starts_with(&root) || p == root {
            return Err("This isn't part of the scan".into());
        }
        engine::guard::check(&p, &set).map_err(|e| format!("{}: {e}", paths::file_name(&p)))?;
        let mut i = Item::new("map", &paths::file_name(&p), p.clone());
        i.size = engine::size::of(&p);
        v.push(i);
    }
    store.keep(&v);
    Ok(v)
}

#[tauri::command(async)]
fn live(store: State<Store>) -> status::Snapshot {
    let pinned = settings::load().map(|s| s.pinned).unwrap_or_default();
    store.monitor.lock().unwrap().get_or_insert_with(Default::default).sample(&pinned)
}

#[tauri::command(async)]
fn list_tools(store: State<Store>) -> Vec<tools::Tool> {
    let v = tools::list();
    *store.tools.lock().unwrap() = v.iter().map(|t| (t.id.clone(), t.clone())).collect();
    v
}

fn find_tool(store: &Store, id: &str) -> Result<tools::Tool, String> {
    store.tools.lock().unwrap().get(id).cloned().ok_or_else(|| "This tool is no longer in the list".into())
}

#[tauri::command(async)]
fn tool_parts(store: State<Store>, id: String) -> Result<Vec<Item>, String> {
    let v = tools::parts(&find_tool(&store, &id)?);
    store.keep(&v);
    Ok(v)
}

#[tauri::command(async)]
fn uninstall_tool(store: State<Store>, id: String) -> Result<(), String> {
    let _one = store.busy.try_lock().map_err(|_| "Another cleanup is still running")?;
    tools::uninstall(&find_tool(&store, &id)?)
}

#[tauri::command(async)]
fn bluetooth() -> Vec<sensors::Device> {
    sensors::devices()
}

#[tauri::command(async)]
fn traffic() -> Result<Vec<network::Traffic>, String> {
    network::by_app()
}

#[tauri::command(async)]
fn speed_test() -> Result<network::Speed, String> {
    network::speed_test()
}

#[tauri::command(async)]
fn low_latency() -> Option<bool> {
    network::low_latency()
}

#[tauri::command(async)]
fn set_low_latency(on: bool) -> Result<(), String> {
    network::set_low_latency(on)
}

#[tauri::command(async)]
fn open_system(what: String) -> Result<(), String> {
    let target = match (what.as_str(), cfg!(windows)) {
        ("access", false) => "x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles",
        ("login", false) => "x-apple.systempreferences:com.apple.LoginItems-Settings.extension",
        ("login", true) => "ms-settings:startupapps",
        _ => return Err("Nothing to open".into()),
    };
    if cfg!(windows) { sys::run("explorer", &[target]).or(Ok(String::new())).map(drop) } else { sys::run("/usr/bin/open", &[target]).map(drop) }
}

#[tauri::command]
fn restart(app: AppHandle) {
    app.restart();
}

fn show(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// True while files are being removed. Also tells the user why the app isn't closing.
fn cleaning(app: &AppHandle) -> bool {
    let busy = app.state::<Store>().busy.try_lock().is_err();
    if busy {
        let _ = app.emit("notice", "Files are still being removed. You can close the app when that's done.");
    }
    busy
}

fn gb(n: u64) -> String {
    format!("{:.1} GB", n as f64 / 1e9)
}

fn tray(app: &tauri::App) -> tauri::Result<()> {
    let line = |id: &str| MenuItem::with_id(app, id, "…", false, None::<&str>);
    let (disk, cpu, mem, net) = (line("disk")?, line("cpu")?, line("mem")?, MenuItem::with_id(app, "net", "…", true, None::<&str>)?);
    let open = MenuItem::with_id(app, "open", format!("Open {}", brand::get().name), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&disk, &cpu, &mem, &net, &PredefinedMenuItem::separator(app)?, &open, &quit])?;
    tauri::tray::TrayIconBuilder::with_id("main")
        .icon_templated(tauri::image::Image::from_bytes(include_bytes!("../icons/tray.png"))?)
        .tooltip(&brand::get().name)
        .menu(&menu)
        .on_menu_event(|app, e| match e.id().as_ref() {
            "open" => show(app),
            "net" => { show(app); let _ = app.emit("go", "network"); }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    std::thread::spawn(move || {
        let mut m = status::Monitor::default();
        loop {
            std::thread::sleep(std::time::Duration::from_secs(4));
            let s = m.sample(&[]);
            let _ = disk.set_text(format!("Disk  {} free", gb(s.disk_free)));
            let _ = cpu.set_text(format!("CPU  {:.0}%", s.cpu));
            let _ = mem.set_text(format!("Memory  {} of {}", gb(s.memory_used), gb(s.memory_total)));
            let _ = net.set_text(format!("Network  ↓ {:.1}  ↑ {:.1} MB/s", s.down_rate as f64 / 1e6, s.up_rate as f64 / 1e6));
        }
    });
    Ok(())
}

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            show(app);
            if args.iter().any(|a| a == "--scan") {
                let _ = app.emit("scan-now", ());
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .manage(Store::default())
        .setup(|app| {
            tray(app)?;
            Ok(())
        })
        .on_window_event(|w, e| {
            // Closing the window quits the app. Only a cleanup that's still running holds it open.
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                if cleaning(w.app_handle()) {
                    api.prevent_close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            overview, get_settings, save_settings, scan_clean, scan_projects, scan_files, remove, empty_trash, get_history, undo, reveal,
            list_apps, app_icon, app_parts, run_uninstaller, check_updates, install_update, list_startup, set_startup, remove_startup,
            list_tasks, run_tasks, list_snapshots, delete_snapshots, map_scan, map_list, map_pick, live, list_tools, tool_parts, uninstall_tool, bluetooth, traffic, speed_test, low_latency, set_low_latency, open_system, restart
        ])
        .build(tauri::generate_context!())
        .expect("the app starts");
    app.run(|app, event| {
        // Cmd+Q and "Quit" in the menu bar end up here too.
        if let tauri::RunEvent::ExitRequested { api, .. } = event {
            if cleaning(app) {
                api.prevent_exit();
            }
        }
    });
}
