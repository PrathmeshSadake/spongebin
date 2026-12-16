//! End-to-end tests against a throwaway home folder. One test function, because HOME is global.
#![cfg(unix)]
use engine::{analyze, clean, guard, history, projects, scan, settings, settings::Settings, Item};
use std::fs;
use std::path::{Path, PathBuf};

fn write(p: &Path, bytes: usize) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, vec![7u8; bytes]).unwrap();
}

#[test]
fn never_removes_the_wrong_thing() {
    let home = std::env::temp_dir().canonicalize().unwrap().join(format!("engine-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&home);
    fs::create_dir_all(&home).unwrap();
    std::env::set_var("HOME", &home);
    let h = |s: &str| home.join(s);
    let set = Settings::default();

    // --- guard
    for bad in ["", "Documents", "Library", "Library/Caches", ".ssh", ".ssh/id_rsa", "Library/Keychains/x", "code/app/.git", "code/app/.git/objects",
                "Pictures/Photos Library.photoslibrary", "Pictures/Photos Library.photoslibrary/originals", "Library/Mobile Documents/x", "DOCUMENTS", ".SSH/id_rsa"] {
        write(&h(bad).join("f"), 1);
        assert!(guard::check(&h(bad), &set).is_err(), "{bad} must be refused");
    }
    for bad in ["/", "/Users", "/System/Library/x", "/usr/bin/ls", "/Applications", "/etc/hosts", "relative/x"] {
        assert!(guard::check(Path::new(bad), &set).is_err(), "{bad} must be refused");
    }
    assert!(guard::check(&h("code/../Documents"), &set).is_err(), "no dot-dot");
    // A link in the middle of a path can't smuggle a removal into a protected folder.
    std::os::unix::fs::symlink(h(".ssh"), h("sneaky")).unwrap();
    assert!(guard::check(&h("sneaky/id_rsa"), &set).is_err());

    // --- projects
    write(&h("code/app/package.json"), 2);
    write(&h("code/app/node_modules/a/index.js"), 300_000);
    write(&h("code/app/node_modules/a/node_modules/b/index.js"), 300_000);
    write(&h("code/notes/node_modules/mine.txt"), 300_000); // no package.json: not ours
    write(&h("code/photos/dist/holiday.jpg"), 300_000); // just a folder called dist
    write(&h("Library/Thing/package.json"), 2);
    write(&h("Library/Thing/node_modules/x.js"), 300_000); // inside an app's data
    let found = projects::items(&[home.clone()], false);
    assert_eq!(found.iter().map(|i| i.paths[0].clone()).collect::<Vec<_>>(), vec![h("code/app/node_modules")]);
    assert!(found[0].selected, "node_modules is selected for every project, even recent ones");

    // --- protected paths, in both directions
    let guarded = Settings { protected: vec![h("code/app/node_modules/a")], ..Default::default() };
    assert!(guard::check(&h("code/app/node_modules"), &guarded).is_err(), "contains a protected path");
    assert!(guard::check(&h("code/app/node_modules/a/index.js"), &guarded).is_err(), "inside a protected path");
    settings::save(&Settings { protected: vec![h("code/app")], ..Default::default() }).unwrap();
    let r = clean::remove(&found, true, false, |_, _, _| {}).unwrap();
    assert_eq!((r.removed, r.problems.len()), (0, 1));
    assert!(h("code/app/node_modules").exists());

    // --- dry run changes nothing, the real run removes it and records it
    settings::save(&Settings::default()).unwrap();
    let r = clean::remove(&found, true, true, |_, _, _| {}).unwrap();
    assert!(r.freed >= 600_000 && h("code/app/node_modules").exists());
    assert!(history::load(10).is_empty());
    let r = clean::remove(&found, true, false, |_, _, _| {}).unwrap();
    assert_eq!(r.removed, 1);
    assert!(!h("code/app/node_modules").exists() && h("code/app/package.json").exists());
    assert_eq!(history::load(10).len(), 1);

    // --- deleting a link leaves its target alone
    write(&h("real/data.txt"), 10);
    std::os::unix::fs::symlink(h("real"), h("link")).unwrap();
    clean::remove(&[Item::new("x", "link", h("link"))], true, false, |_, _, _| {}).unwrap();
    assert!(!h("link").exists() && h("real/data.txt").exists());

    // --- duplicates: choosing every copy still leaves one, also across two cleanups
    for n in ["a", "b", "c"] {
        write(&h(&format!("Downloads/{n}.bin")), 200_000);
    }
    let left = || ["a", "b", "c"].iter().filter(|n| h(&format!("Downloads/{n}.bin")).exists()).count();
    let d: Vec<Item> = analyze::duplicates_in(&h("Downloads"), 100_000);
    assert_eq!(d.len(), 3);
    clean::remove(&d[..1], true, false, |_, _, _| {}).unwrap();
    assert_eq!(left(), 2);
    clean::remove(&d[1..], true, false, |_, _, _| {}).unwrap();
    assert_eq!(left(), 1);

    // --- cache rules
    write(&h(".npm/_cacache/blob"), 500_000);
    write(&h("Library/Caches/com.apple.thing/x"), 5_000_000);
    let items = scan::clean(&Settings::default(), false, |_, _| {});
    if cfg!(target_os = "macos") {
        assert!(items.iter().any(|i| i.owner == "npm"));
        assert!(!items.iter().any(|i| i.paths.iter().any(|p| p.to_string_lossy().contains("com.apple.thing"))));
    }

    // --- a damaged settings file stops cleaning instead of forgetting what's protected
    fs::write(engine::paths::data_dir().join("settings.json"), "{ nope").unwrap();
    assert!(clean::remove(&found, true, false, |_, _, _| {}).is_err());
    fs::remove_file(engine::paths::data_dir().join("settings.json")).unwrap();

    // --- Trash and undo. Uses the real Trash for one tiny file, then takes it back out.
    #[cfg(target_os = "macos")]
    {
        let f: PathBuf = h("Documents/engine-undo-test.txt");
        write(&f, 12);
        let r = clean::remove(&[Item::new("x", "undo", f.clone())], false, false, |_, _, _| {}).unwrap();
        assert!(r.removed == 1 && !f.exists());
        let u = history::undo(&r.run).unwrap();
        println!("undo: restored {} failed {:?}", u.restored, u.failed);
        assert!(f.exists(), "put back");
        assert_eq!(history::undo(&r.run).unwrap().restored, 0, "undo only happens once");
    }
    fs::remove_dir_all(&home).unwrap();
}
