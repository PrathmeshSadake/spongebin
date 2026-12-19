// Copies brand.json into the files that can't read it themselves.
import { readFileSync, writeFileSync } from 'node:fs'

const root = new URL('../', import.meta.url)
const b = JSON.parse(readFileSync(new URL('brand.json', root)))
if (!/^[a-z][a-z0-9-]*$/.test(b.slug)) throw new Error('brand.json: slug may use a-z, 0-9 and dashes')
if (!/^[a-zA-Z0-9-]+(\.[a-zA-Z0-9-]+){2,}$/.test(b.bundleId)) throw new Error('brand.json: bundleId needs three parts, like com.company.app')

const conf = {
  $schema: '../node_modules/@tauri-apps/cli/config.schema.json',
  productName: b.name,
  mainBinaryName: b.slug,
  version: b.version,
  identifier: b.bundleId,
  build: { frontendDist: '../dist', devUrl: 'http://localhost:5199', beforeDevCommand: 'npm run ui:dev', beforeBuildCommand: 'npm run ui:build' },
  app: {
    windows: [{ label: 'main', title: b.name, width: 1120, height: 760, minWidth: 980, minHeight: 600, titleBarStyle: 'Overlay', hiddenTitle: true, trafficLightPosition: { x: 18, y: 22 } }],
    security: { csp: "default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; connect-src ipc: http://ipc.localhost" },
  },
  bundle: {
    active: true,
    targets: ['app', 'nsis'],
    publisher: b.publisher,
    copyright: b.copyright,
    shortDescription: b.tagline,
    category: 'Utility',
    icon: ['icons/32x32.png', 'icons/128x128.png', 'icons/128x128@2x.png', 'icons/icon.icns', 'icons/icon.ico'],
    macOS: { minimumSystemVersion: '12.0', signingIdentity: '-', entitlements: 'Entitlements.plist' },
    windows: { nsis: { installMode: 'currentUser' } },
  },
}
writeFileSync(new URL('src-tauri/tauri.conf.json', root), JSON.stringify(conf, null, 2) + '\n')
const html = new URL('ui/index.html', root)
writeFileSync(html, readFileSync(html, 'utf8').replace(/<title>.*<\/title>/, `<title>${b.name.replace(/[<&]/g, '')}</title>`))
console.log(`Brand: ${b.name} (${b.bundleId}) ${b.version}`)
