// Plain words for process names people often wonder about.
const known = [
  [/^WindowServer$/, 'Draws everything on your screen. It works harder with more windows, displays and animations.'],
  [/^kernel_task$/, 'The core of macOS. High use often means it is holding the processor back to cool the Mac down.'],
  [/^launchd$/, 'Starts and watches every other process. It is always there.'],
  [/^(mds|mds_stores|mdworker.*|mdbulkimport|corespotlightd)$/, 'Spotlight, building the search index. Busy after big file changes, then quiet again.'],
  [/^(photoanalysisd|photolibraryd|mediaanalysisd)$/, 'Photos, recognising faces and scenes. It mostly runs while the Mac is charging.'],
  [/^(backupd|backupd-helper)$/, 'Time Machine, making a backup.'],
  [/^(cloudd|bird|fileproviderd)$/, 'Keeps iCloud and other cloud folders in sync.'],
  [/^(coreaudiod)$/, 'Plays and records sound.'],
  [/^(bluetoothd)$/, 'Talks to Bluetooth devices.'],
  [/^(mDNSResponder|symptomsd|networkd|rapportd|sharingd)$/, 'Part of networking: looking up addresses, or finding devices near you.'],
  [/^(trustd|syspolicyd|XprotectService|Xprotect.*|tccd|securityd)$/, 'A security check by macOS, for example on an app that was just opened.'],
  [/^(softwareupdated|softwareupdate_.*|installd)$/, 'Looks for, downloads or installs macOS updates.'],
  [/^(Finder|Dock|SystemUIServer|ControlCenter|NotificationCenter|Spotlight|loginwindow)$/, 'Part of the macOS desktop itself.'],
  [/^(Google Chrome|Chromium|Brave Browser|Microsoft Edge|Arc|Comet).*Helper/, 'One of the browser’s own helpers. Each tab, extension and video can have one, so closing tabs lowers this.'],
  [/^(com\.apple\.WebKit.*|Safari.*)$/, 'Safari or a web page inside another app.'],
  [/Helper( \(|$)/, 'A helper of the app in its name. Quitting that app stops it too.'],
  [/^(node|bun|deno)$/, 'Runs JavaScript outside a browser. Usually a development server, a build or a coding tool.'],
  [/^(python.*|Python|ruby|java|php)$/, 'Runs a program written in this language. Often a script or server you started.'],
  [/^(com\.docker\..*|Docker.*|docker|qemu.*|com\.apple\.Virtualization.*)$/, 'Docker or another virtual machine. It keeps its memory while it is open.'],
  [/^(claude|codex|gemini|opencode|ollama.*)$/, 'An AI tool. Local models use a lot of memory while loaded.'],
  [/^(mysqld|postgres|redis-server|mongod|mariadbd)$/, 'A database server. Stop it if you are not working on a project that needs it.'],
  [/^(rust-analyzer|tsserver|clangd|gopls|sourcekit-lsp)$/, 'Gives a code editor its suggestions and error checks.'],
  [/^(svchost|System|csrss|dwm|explorer|MsMpEng|SearchIndexer)$/i, 'Part of Windows.'],
]
export function explain(p) {
  const hit = known.find(([re]) => re.test(p.name))
  if (hit) return hit[1]
  const inApp = p.path.match(/([^/]+)\.app\//)
  if (inApp) return `Belongs to the app ${inApp[1]}. Quitting that app stops it.`
  if (/^\/(System|usr\/(libexec|sbin))\//.test(p.path)) return 'A part of macOS. It starts and stops by itself.'
  return 'A program or background task started by you or by an app.'
}
