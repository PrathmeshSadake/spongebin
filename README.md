<p align="center"><img src="src-tauri/icons/icon.png" width="112" height="112" alt="Spongebin logo"></p>
<h1 align="center">Spongebin</h1>
<p align="center">See what is filling your disk, then clear it.<br>A desktop cleaner for macOS and Windows, built with Rust and <a href="https://tauri.app">Tauri 2</a>.</p>

One checkbox deletes `node_modules` from every project on your computer. The rest of the app finds caches, old AI tool
sessions, large files, duplicates and the files apps leave behind. No Electron, no account, no tracking.

| Light | Dark |
|---|---|
| ![Home screen, light](docs/home-light.png) | ![Home screen, dark](docs/home-dark.png) |
| ![Projects](docs/projects.png) | ![Apps](docs/apps.png) |
| ![AI tools](docs/ai-tools.png) | ![Storage map](docs/storage.png) |
| ![Health](docs/health.png) | ![Settings](docs/settings.png) |

<sub>Screenshots use sample data.</sub>

## Contents

- [What it does](#what-it-does)
- [Install](#install)
- [First run](#first-run)
- [Try it safely](#try-it-safely)
- [Command line](#command-line)
- [Local development](#local-development)
- [Build the installers](#build-the-installers)
- [How removal stays safe](#how-removal-stays-safe)
- [Project layout](#project-layout)
- [Troubleshooting](#troubleshooting)
- [Not built yet](#not-built-yet)

## What it does

| Section | Pages |
|---|---|
| Clean | **Clean up**: browser, app and developer caches, system data, installers, leftovers, and `node_modules` in every project. **Projects**: one card per project with its build folders. **AI tools**: caches, old versions, old sessions, worktrees, and assistants you no longer use. **History**: everything that was removed, with a way to put it back from the Trash |
| Apps | **Installed**: uninstall apps with their leftovers. **Command line**: tools from Homebrew, npm and Bun. **Updates**: Homebrew, the App Store, and Sparkle and Electron apps. **Startup**: what starts on its own |
| Storage | **Map**: folders by size, what they are, and what grew. Right-click for more. **Large files**: your files over 50 MB. **Duplicates**: exact copies |
| Health | **Live**: processor, memory, graphics, disk, power, fans, batteries, and processes explained in plain words. **Network**: traffic per app, speed test, Wi-Fi Low Latency. **Maintenance**: one-off fixes and Time Machine snapshots |
| Settings | Your name for the greeting, how files are removed, protected folders, project folders, appearance |

On Windows, traffic per app, the speed test, fans, power, battery details and leftovers of removed apps aren't available.

The app scans when it opens, so each page is filled in by the time you get to it. Scanning only reads.
Shortcuts: Cmd/Ctrl+1 to 5 switch sections, and Cmd/Ctrl+B collapses the sidebar.

## Install

Download the newest version from the [Releases page](https://github.com/PrathmeshSadake/spongebin/releases/latest).

### macOS (12 or later, Apple silicon and Intel)

1. Download the file ending in `universal.dmg`, open it and drag Spongebin to Applications.
2. Open Spongebin. The app isn't signed with a paid Apple certificate, so macOS blocks it the first time.
3. Open **System Settings > Privacy & Security**, scroll down to the message about Spongebin and choose **Open Anyway**.

### Windows (10 or 11, 64-bit)

1. Download the file ending in `windows-setup.exe` and run it. It installs for your account only, without administrator rights.
2. If SmartScreen appears, choose **More info**, then **Run anyway**. It appears because the app isn't signed.

Every Windows build is installed and tested on a real machine by GitHub before release, but it's newer than the Mac version.
Please [report](https://github.com/PrathmeshSadake/spongebin/issues) anything that looks wrong.

### Build it yourself

1. Install the tools:
   - **Both:** [Node.js](https://nodejs.org) 22 or later and [Rust](https://rustup.rs)
   - **macOS:** Apple's command line tools, with `xcode-select --install`
   - **Windows:** the [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++**
2. In a new terminal:

   ```sh
   git clone https://github.com/PrathmeshSadake/spongebin.git
   cd spongebin
   npm install
   npm run build
   ```

3. Open the `.dmg` or `windows-setup.exe` in the `release` folder. A copy you built on your own Mac opens without the extra step above.

### Uninstall

Quit the app and move it to the Trash, or use Installed apps on Windows. Settings and history are kept in:

- macOS: `~/Library/Application Support/desktop-cleaner-data`
- Windows: `%APPDATA%\desktop-cleaner-data`

Set **Scan on a schedule** to Off in Settings first if you turned it on.

## First run

1. Open the app. It scans by itself, and scanning only looks. macOS may ask for access to Desktop, Documents and Downloads.
2. Optional: allow **Full Disk Access** in System Settings > Privacy & Security, then reopen the app. Without it, Safari's cache,
   the Trash and data inside sandboxed apps are left out. macOS may ask for this again after you install a new build.
3. Tick **Delete node_modules in every project** if you want that, and use **Choose projects** to leave some out.
   Projects you worked on this week are labelled, but they are included.
4. Press **Review and clean**. You see the exact paths before anything happens.
5. Choose how to remove them. **Move to Trash** can be undone, but frees no space until you empty the Trash.
   **Delete permanently** frees the space at once and can't be undone.

Closing the window quits the app, unless files are still being removed. The menu bar item is there while the app is open.

## Try it safely

This runs the app against a throwaway home folder on macOS, so you can press every cleaning button without touching your own files:

```sh
export DEMO="$(mktemp -d)"
mkdir -p "$DEMO/code/shop/node_modules/demo" "$DEMO/Documents" "$DEMO/Library"
echo '{}' > "$DEMO/code/shop/package.json"
head -c 5000000 /dev/urandom > "$DEMO/code/shop/node_modules/demo/file"
echo 'keep me' > "$DEMO/Documents/note.txt"

HOME="$DEMO" /Applications/Spongebin.app/Contents/MacOS/spongebin
```

Quit any running copy first, because only one can run at a time. Then wait for the scan, tick the `node_modules` box, and clean. Only `node_modules` should go; `package.json` and
`note.txt` should stay. The **Apps** pages, **Health > Network** and **Health > Maintenance** still act on the real computer, so leave those alone during this test.
Files you move to the Trash go to your real Trash, and the **Empty Trash** button can't reach it from this test.

What to check:

- [ ] The checkbox finds your projects, and unticking one keeps it
- [ ] The review list shows only paths you expect
- [ ] **Put back** restores what you moved to the Trash
- [ ] A folder added under **Settings > Protected folders** is never listed again
- [ ] Light, Dark and Auto all look right

## Command line

The build also makes `release/spongebin-cli`. Cleaning commands only preview until you add `--yes`.

```sh
./release/spongebin-cli scan --node-modules      # list what can be cleaned
./release/spongebin-cli purge                    # preview: node_modules in every project
./release/spongebin-cli purge --yes              # move them to the Trash
./release/spongebin-cli purge --yes --permanent  # delete them for good
./release/spongebin-cli analyze ~/Library        # biggest folders
./release/spongebin-cli history                  # what was removed
./release/spongebin-cli undo RUN                 # put one cleanup back
./release/spongebin-cli help
```

`scan`, `clean`, `purge`, `analyze`, `status` and `history` accept `--json`. Exit codes: 0 done, 1 error, 2 some items couldn't be removed.

## Local development

Install the tools from [Build it yourself](#build-it-yourself) first.

```sh
npm install
npm run dev
```

`npm run dev` opens the real app and reloads the interface as you edit. Changes to Rust code rebuild and restart it.
It works on your real files, so cleaning in it is real.

| Command | What it does |
|---|---|
| `npm run dev` | Run the app with live reload |
| `npm run ui:dev` | Only the interface, at http://localhost:5199 with sample data. Deletes nothing |
| `npm test` | Engine tests, including the removal safety tests on a throwaway home folder |
| `npm run build` | Build the app and put the results in `release/` |
| `npm run rename -- "New Name"` | Change the app's name everywhere. Edits `brand.json` |
| `npm run icons` | Redraw the icons from `brand-assets/*.svg` (macOS only) |

**Add a cleanup rule.** Add an entry to a file in `rules/`. [`rules/README.md`](rules/README.md) explains each field. No Rust needed.

**Change the look.** Colours, type and spacing are at the top of `ui/app.css`, with light and dark versions. There are no borders:
surfaces are told apart by tone. Fonts are bundled, so the app looks the same everywhere and works offline: Montserrat for
titles and Inter for everything else, both under the SIL Open Font License.

**Change the logo.** Replace `brand-assets/sidebar-logo.png` with a square PNG on a transparent background, 1024 x 1024 if you can.
Then run `npm run icons` and `npm run build`. The app icon is made from the same file, on a dark tile.

| Optional file in `brand-assets/` | What it does |
|---|---|
| `sidebar-logo-dark.png` | A different sidebar logo for dark mode |
| `icon.png` | A finished 1024 x 1024 app icon, used as it is. Round the corners yourself |
| `tray.svg` | The menu bar icon. Black on transparent; macOS colours it |

If a cut-out image has specks or a faint outline left around it, clean it with `swift scripts/cutout.swift in.png out.png`.

**Change removal code.** Run `npm test`, and add a case to `crates/engine/tests/safety.rs` for anything new.

**Generated file.** `src-tauri/tauri.conf.json` comes from `brand.json` and `scripts/sync-brand.mjs`. Edit those instead.

## Build the installers

`npm run build` builds for the computer you're on. To build both platforms on GitHub, open the **Actions** tab, choose **Build** and
press **Run workflow**, or push a tag such as `v0.1.0`. The macOS build there runs on both Apple silicon and Intel. Download the
results from the finished run. The Windows job also installs the app, cleans a test folder and opens it (`scripts/smoke.ps1`).

## How removal stays safe

- The window sends item ids, never paths. The engine keeps what each id stands for.
- Every cleanup path passes `crates/engine/src/guard.rs` right before removal. It refuses standard folders, credentials, mail, cloud
  folders, photo libraries, Git history, anything you protected, and anything outside a short list of places.
- The review sheet lists the exact paths from a dry run.
- Trash is the default, with a way to put things back. Each removal is logged on your computer as it happens.
- If the settings file can't be read, nothing is cleaned, because the protected list would be unknown.
- `node_modules` only counts beside a `package.json`. Build folders with files tracked in Git are never preselected.
- The app goes online only when you open **Updates**, run the speed test, or run a maintenance task that needs to.

## Project layout

| Path | What's there |
|---|---|
| `brand.json` | Name, bundle ID and version |
| `rules/` | Known cleanup locations, with what each is and what happens after |
| `crates/engine/` | Scanning, removal, history, apps, disk map, status |
| `crates/cli/` | Command line version |
| `src-tauri/` | Desktop window and menu bar item |
| `ui/` | Interface |
| `scripts/` | Build, rename and icon scripts |

## Troubleshooting

| Problem | Fix |
|---|---|
| `cargo: command not found` | Run `. ~/.cargo/env`, or open a new terminal |
| `Port 5199 is already in use` | Another `npm run dev` or `npm run ui:dev` is running. Stop it |
| Safari or the Trash is missing | Allow Full Disk Access, then reopen the app |
| Free space didn't change | Empty the Trash. If it still doesn't, look under Health > Maintenance for local snapshots |
| Less space freed than shown | pnpm and Bun can share files between projects, and shared files only free space once |
| The build runs out of disk space | It needs about 2 GB. `target/` can be deleted afterwards |

## Not built yet

Removing unused Intel code from universal apps, the processor's current speed (its top speed is shown), batteries of a paired iPhone
or iPad, camera and microphone alerts, clipboard history, other languages, and signed releases.

## License

[MIT](LICENSE)
