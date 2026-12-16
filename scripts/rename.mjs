// npm run rename -- "New Name" [com.company.app]
import { readFileSync, writeFileSync } from 'node:fs'
import { execFileSync } from 'node:child_process'

const [name, bundleId] = process.argv.slice(2)
if (!name) {
  console.error('Usage: npm run rename -- "New Name" [com.company.app]')
  process.exit(1)
}
const file = new URL('../brand.json', import.meta.url)
const b = JSON.parse(readFileSync(file))
b.name = name
b.slug = name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '')
if (!/^[a-z]/.test(b.slug)) b.slug = `app-${b.slug}`.replace(/-$/, '')
b.bundleId = bundleId ?? `com.${b.slug}.desktop`
b.publisher = name
writeFileSync(file, JSON.stringify(b, null, 2) + '\n')
execFileSync('node', [new URL('./sync-brand.mjs', import.meta.url).pathname], { stdio: 'inherit' })
console.log('Now run: npm run build')
