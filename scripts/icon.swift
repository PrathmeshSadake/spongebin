import AppKit
// icon.swift logo.png out.png : the logo on a dark rounded tile that fills the whole icon.
let a = CommandLine.arguments, n = 1024.0
let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: 1024, pixelsHigh: 1024, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
let g = NSGraphicsContext(bitmapImageRep: rep)!
g.imageInterpolation = .high
NSGraphicsContext.current = g
NSColor(deviceRed: 20 / 255, green: 20 / 255, blue: 19 / 255, alpha: 1).setFill()
NSBezierPath(roundedRect: NSRect(x: 0, y: 0, width: n, height: n), xRadius: 232, yRadius: 232).fill()
let s = n * 0.8
NSImage(contentsOfFile: a[1])!.draw(in: NSRect(x: (n - s) / 2, y: (n - s) / 2, width: s, height: s))
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: a[2]))
