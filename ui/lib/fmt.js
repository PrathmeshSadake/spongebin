export function size(n) {
  if (n == null) return '–'
  const u = ['B', 'KB', 'MB', 'GB', 'TB']
  let i = 0
  while (n >= 1000 && i < 4) { n /= 1000; i++ }
  return `${n.toFixed(i > 1 && n < 100 ? 1 : 0)} ${u[i]}`
}
export function ago(t) {
  if (!t) return ''
  const d = Math.floor((Date.now() / 1000 - t) / 86400)
  if (d < 1) return 'today'
  if (d === 1) return 'yesterday'
  if (d < 30) return `${d} days ago`
  if (d < 365) return d < 60 ? '1 month ago' : `${Math.floor(d / 30)} months ago`
  return d < 730 ? '1 year ago' : `${Math.floor(d / 365)} years ago`
}
export const date = (t) => new Date(t * 1000).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' })
export const sum = (list) => list.reduce((a, i) => a + i.size, 0)
export const count = (n, one, many = one + 's') => `${n.toLocaleString()} ${n === 1 ? one : many}`
export const short = (p, home) => (home && p.startsWith(home) ? '~' + p.slice(home.length) : p)
