// Redraws every icon from brand-assets/*.svg. Needs a Mac with the command line tools.
import { execFileSync } from 'node:child_process'
import { rmSync } from 'node:fs'
const run = (c, a) => execFileSync(c, a, { stdio: 'inherit' })
run('swift', ['scripts/render.swift', 'brand-assets/icon.svg', 'src-tauri/icons/source.png', '1024'])
run('swift', ['scripts/render.swift', 'brand-assets/tray.svg', 'src-tauri/icons/tray.png', '44'])
run('npx', ['tauri', 'icon', 'src-tauri/icons/source.png', '-o', 'src-tauri/icons'])
for (const d of ['android', 'ios']) rmSync(`src-tauri/icons/${d}`, { recursive: true, force: true })
