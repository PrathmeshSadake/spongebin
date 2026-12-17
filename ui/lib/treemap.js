/** Squarified treemap. Returns [{ node, x, y, w, h }] filling a w × h box. */
export function layout(nodes, w, h) {
  const total = nodes.reduce((a, n) => a + n.size, 0)
  if (!total || w <= 0 || h <= 0) return []
  const list = nodes.map((node) => ({ node, area: (node.size / total) * w * h })).filter((n) => n.area > 0)
  const out = []
  let box = { x: 0, y: 0, w, h }
  let i = 0
  const worst = (row, sum, side) => {
    const d = sum / side
    return Math.max(...row.map((r) => Math.max((r.area / d) / d, d / (r.area / d))))
  }
  while (i < list.length) {
    const side = Math.min(box.w, box.h)
    const row = [list[i]]
    let sum = list[i].area
    while (++i < list.length && worst([...row, list[i]], sum + list[i].area, side) <= worst(row, sum, side)) {
      row.push(list[i])
      sum += list[i].area
    }
    const d = sum / side
    let at = 0
    for (const r of row) {
      const len = r.area / d
      out.push(box.w >= box.h ? { node: r.node, x: box.x, y: box.y + at, w: d, h: len } : { node: r.node, x: box.x + at, y: box.y, w: len, h: d })
      at += len
    }
    box = box.w >= box.h ? { x: box.x + d, y: box.y, w: box.w - d, h: box.h } : { x: box.x, y: box.y + d, w: box.w, h: box.h - d }
  }
  return out
}
