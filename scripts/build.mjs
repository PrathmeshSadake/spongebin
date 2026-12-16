// Builds the app and puts finished downloads in release/.
import { readFileSync, mkdirSync, rmSync, cpSync, symlinkSync, existsSync, readdirSync } from 'node:fs'
import { execFileSync } from 'node:child_process'
import { join } from 'node:path'

const b = JSON.parse(readFileSync('brand.json'))
const target = process.argv.includes('--target') ? process.argv[process.argv.indexOf('--target') + 1] : null
const run = (cmd, args) => execFileSync(cmd, args, { stdio: 'inherit', shell: process.platform === 'win32' })
const mac = process.platform === 'darwin'
const t = target ? ['--target', target] : []

run('npx', ['tauri', 'build', '--bundles', mac ? 'app' : 'nsis', ...t])
const out = join('target', target ?? '', 'release')
mkdirSync('release', { recursive: true })

if (mac) {
  if (target !== 'universal-apple-darwin') {
    run('cargo', ['build', '--release', '-p', 'cli', ...t])
    cpSync(join(out, 'cli'), join('release', `${b.slug}-cli`))
  }
  const arch = target?.startsWith('universal') ? 'universal' : target?.startsWith('x86_64') || (!target && process.arch === 'x64') ? 'intel' : 'apple-silicon'
  const app = join(out, 'bundle', 'macos', `${b.name}.app`)
  run('codesign', ['--verify', '--deep', '--strict', app])
  const stage = join(out, 'dmg-stage')
  rmSync(stage, { recursive: true, force: true })
  mkdirSync(stage, { recursive: true })
  run('ditto', [app, join(stage, `${b.name}.app`)])
  symlinkSync('/Applications', join(stage, 'Applications'))
  const dmg = join('release', `${b.slug}-${b.version}-${arch}.dmg`)
  run('hdiutil', ['create', '-quiet', '-ov', '-fs', 'HFS+', '-format', 'UDZO', '-volname', b.name, '-srcfolder', stage, dmg])
  rmSync(stage, { recursive: true, force: true })
} else {
  run('cargo', ['build', '--release', '-p', 'cli', ...t])
  cpSync(join(out, 'cli.exe'), join('release', `${b.slug}-cli.exe`))
  const nsis = join(out, 'bundle', 'nsis')
  if (existsSync(nsis)) for (const f of readdirSync(nsis)) if (f.includes(b.version)) cpSync(join(nsis, f), join('release', `${b.slug}-${b.version}-windows-setup.exe`))
}
console.log('\nReady in release/:\n  ' + readdirSync('release').join('\n  '))
