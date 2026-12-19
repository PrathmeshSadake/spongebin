import AppKit
// cutout.swift in.png out.png [size]
// Cleans a cut-out image: drops faint leftovers and stray specks, trims the empty edges and centres it on a square.
let a = CommandLine.arguments
let src = NSBitmapImageRep(data: try! Data(contentsOf: URL(fileURLWithPath: a[1])))!
let w = src.pixelsWide, h = src.pixelsHigh, n = a.count > 3 ? Int(a[3])! : 1024
var px = [UInt8](repeating: 0, count: w * h * 4)
let rgb = CGColorSpace(name: CGColorSpace.sRGB)!
let info = CGImageAlphaInfo.premultipliedLast.rawValue
let c = CGContext(data: &px, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4, space: rgb, bitmapInfo: info)!
c.draw(src.cgImage!, in: CGRect(x: 0, y: 0, width: w, height: h))
c.flush()
// Solid shapes are big connected areas of mostly opaque pixels. Anything else is a leftover.
var label = [Int32](repeating: 0, count: w * h), sizes = [0], stack = [Int]()
for s in 0..<(w * h) where label[s] == 0 && px[s * 4 + 3] > 150 {
  let id = Int32(sizes.count); sizes.append(0); label[s] = id; stack.append(s)
  while let p = stack.popLast() {
    sizes[Int(id)] += 1
    let x = p % w, y = p / w
    for (nx, ny) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] where nx >= 0 && ny >= 0 && nx < w && ny < h {
      let q = ny * w + nx
      if label[q] == 0 && px[q * 4 + 3] > 150 { label[q] = id; stack.append(q) }
    }
  }
}
let keep = label.map { $0 > 0 && sizes[Int($0)] > w * h / 400 }
var faint = 0, x0 = w, y0 = h, x1 = 0, y1 = 0
for y in 0..<h { for x in 0..<w {
  let p = y * w + x
  if keep[p] { x0 = min(x0, x); x1 = max(x1, x); y0 = min(y0, y); y1 = max(y1, y); continue }
  // Keep the soft edge: pixels right next to a solid one.
  var near = false
  for (nx, ny) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] where nx >= 0 && ny >= 0 && nx < w && ny < h { near = near || keep[ny * w + nx] }
  if !near { if px[p * 4 + 3] > 0 { faint += 1 }; for k in 0..<4 { px[p * 4 + k] = 0 } }
} }
print("shapes kept:", sizes.filter { $0 > w * h / 400 }.count, "leftover pixels removed:", faint)
let clean = CGContext(data: &px, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4, space: rgb, bitmapInfo: info)!.makeImage()!
  .cropping(to: CGRect(x: x0, y: y0, width: x1 - x0 + 1, height: y1 - y0 + 1))!
let o = CGContext(data: nil, width: n, height: n, bitsPerComponent: 8, bytesPerRow: 0, space: rgb, bitmapInfo: info)!
o.interpolationQuality = .high
let k = Double(n) * 0.98 / Double(max(clean.width, clean.height)), cw = Double(clean.width) * k, ch = Double(clean.height) * k
o.draw(clean, in: CGRect(x: (Double(n) - cw) / 2, y: (Double(n) - ch) / 2, width: cw, height: ch))
try! NSBitmapImageRep(cgImage: o.makeImage()!).representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: a[2]))
