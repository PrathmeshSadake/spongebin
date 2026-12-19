// Makes the app icon from brand-assets/sidebar-logo.png on a dark tile, or uses brand-assets/icon.png as it is
// if you add one (1024 x 1024). Needs a Mac with the command line tools.
import { execFileSync } from 'node:child_process'
import { copyFileSync, existsSync, rmSync } from 'node:fs'
const run = (c, a) => execFileSync(c, a, { stdio: 'inherit' })
const out = 'src-tauri/icons/source.png'
if (existsSync('brand-assets/icon.png')) copyFileSync('brand-assets/icon.png', out)
else run('swift', ['scripts/icon.swift', 'brand-assets/sidebar-logo.png', out])
run('swift', ['scripts/render.swift', 'brand-assets/tray.svg', 'src-tauri/icons/tray.png', '44'])
run('npx', ['tauri', 'icon', out, '-o', 'src-tauri/icons'])
for (const d of ['android', 'ios']) rmSync(`src-tauri/icons/${d}`, { recursive: true, force: true })
