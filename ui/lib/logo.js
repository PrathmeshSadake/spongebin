// The sidebar logo: brand-assets/sidebar-logo.png (or .webp, .svg).
// sidebar-logo-dark.* is optional; without it, dark mode uses the same image.
const files = import.meta.glob('../../brand-assets/sidebar-logo*.{png,webp,svg}', { eager: true, import: 'default' })
const pick = (name) => ['png', 'webp', 'svg'].map((ext) => files[`../../brand-assets/${name}.${ext}`]).find(Boolean)
export const light = pick('sidebar-logo')
export const dark = pick('sidebar-logo-dark') ?? light
