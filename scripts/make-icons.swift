// Renders the app icon (an isometric Rubik's cube) into packaging/icons.
// Usage: swift scripts/make-icons.swift
import CoreGraphics
import Foundation
import ImageIO

let root = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
let out = root.appendingPathComponent("packaging/icons")

struct Face {
    let origin: CGPoint
    let u: CGVector
    let v: CGVector
    let rgb: (CGFloat, CGFloat, CGFloat)
    let light: CGFloat
}

func color(_ rgb: (CGFloat, CGFloat, CGFloat), _ light: CGFloat = 1) -> CGColor {
    CGColor(srgbRed: rgb.0 / 255 * light, green: rgb.1 / 255 * light, blue: rgb.2 / 255 * light, alpha: 1)
}

// Layout on a 1024 canvas, y down; the same palette and faces (U, F, R) as the app's 3D view.
let center = CGPoint(x: 512, y: 532)
let edge: CGFloat = 290
let half = edge * cos(.pi / 6)
let top = CGPoint(x: center.x, y: center.y - edge)
let left = CGPoint(x: center.x - half, y: center.y - edge / 2)
let right = CGPoint(x: center.x + half, y: center.y - edge / 2)
let faces = [
    Face(origin: left, u: CGVector(dx: half, dy: edge / 2), v: CGVector(dx: half, dy: -edge / 2),
         rgb: (0xFF, 0xD5, 0x00), light: 1.0),
    Face(origin: left, u: CGVector(dx: half, dy: edge / 2), v: CGVector(dx: 0, dy: edge),
         rgb: (0xFF, 0x58, 0x00), light: 0.9),
    Face(origin: center, u: CGVector(dx: half, dy: -edge / 2), v: CGVector(dx: 0, dy: edge),
         rgb: (0x00, 0x51, 0xBA), light: 0.78),
]
let body = [top, right, CGPoint(x: right.x, y: right.y + edge), CGPoint(x: center.x, y: center.y + edge),
            CGPoint(x: left.x, y: left.y + edge), left]

func render(size: Int) -> CGImage {
    let ctx = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0,
                        space: CGColorSpace(name: CGColorSpace.sRGB)!,
                        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    let scale = CGFloat(size) / 1024
    ctx.translateBy(x: 0, y: CGFloat(size))
    ctx.scaleBy(x: scale, y: -scale)

    let tile = CGPath(roundedRect: CGRect(x: 100, y: 100, width: 824, height: 824),
                      cornerWidth: 185, cornerHeight: 185, transform: nil)
    ctx.saveGState()
    ctx.addPath(tile)
    ctx.clip()
    let gradient = CGGradient(colorsSpace: nil, colors: [color((0x34, 0x39, 0x46)), color((0x15, 0x17, 0x1D))] as CFArray,
                              locations: [0, 1])!
    ctx.drawLinearGradient(gradient, start: CGPoint(x: 512, y: 100), end: CGPoint(x: 512, y: 924), options: [])

    // Shadow offset and blur live in device pixels, so they scale by hand; the tile clip stays on.
    ctx.setShadow(offset: CGSize(width: 0, height: -24 * scale), blur: 48 * scale,
                  color: CGColor(gray: 0, alpha: 0.55))
    ctx.setFillColor(color((0x10, 0x10, 0x12)))
    ctx.setStrokeColor(color((0x10, 0x10, 0x12)))
    ctx.setLineWidth(22)
    ctx.setLineJoin(.round)
    ctx.addLines(between: body)
    ctx.closePath()
    ctx.drawPath(using: .fillStroke)
    ctx.restoreGState()

    let margin: CGFloat = 0.045
    let cell = 1.0 / 3.0
    for face in faces {
        ctx.saveGState()
        ctx.concatenate(CGAffineTransform(a: face.u.dx, b: face.u.dy, c: face.v.dx, d: face.v.dy,
                                          tx: face.origin.x, ty: face.origin.y))
        ctx.setFillColor(color(face.rgb, face.light))
        for i in 0..<3 {
            for j in 0..<3 {
                let rect = CGRect(x: CGFloat(i) * cell + margin, y: CGFloat(j) * cell + margin,
                                  width: cell - 2 * margin, height: cell - 2 * margin)
                ctx.addPath(CGPath(roundedRect: rect, cornerWidth: 0.05, cornerHeight: 0.05, transform: nil))
            }
        }
        ctx.fillPath()
        ctx.restoreGState()
    }
    return ctx.makeImage()!
}

func png(_ image: CGImage) -> Data {
    let data = NSMutableData()
    let dest = CGImageDestinationCreateWithData(data, "public.png" as CFString, 1, nil)!
    CGImageDestinationAddImage(dest, image, nil)
    CGImageDestinationFinalize(dest)
    return data as Data
}

try FileManager.default.createDirectory(at: out, withIntermediateDirectories: true)

// macOS: an .iconset folder turned into .icns by iconutil.
let iconset = FileManager.default.temporaryDirectory.appendingPathComponent("AppIcon.iconset")
try? FileManager.default.removeItem(at: iconset)
try FileManager.default.createDirectory(at: iconset, withIntermediateDirectories: true)
for base in [16, 32, 128, 256, 512] {
    try png(render(size: base)).write(to: iconset.appendingPathComponent("icon_\(base)x\(base).png"))
    try png(render(size: base * 2)).write(to: iconset.appendingPathComponent("icon_\(base)x\(base)@2x.png"))
}
let iconutil = Process()
iconutil.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
iconutil.arguments = ["-c", "icns", iconset.path, "-o", out.appendingPathComponent("AppIcon.icns").path]
try iconutil.run()
iconutil.waitUntilExit()

// Windows: an .ico holding PNG entries.
let sizes = [16, 24, 32, 48, 64, 128, 256]
let images = sizes.map { png(render(size: $0)) }
var ico = Data([0, 0, 1, 0, UInt8(sizes.count), 0])
var offset = 6 + 16 * sizes.count
func le<T: FixedWidthInteger>(_ value: T) -> Data { withUnsafeBytes(of: value.littleEndian) { Data($0) } }
for (size, image) in zip(sizes, images) {
    ico.append(contentsOf: [UInt8(size % 256), UInt8(size % 256), 0, 0])
    ico.append(le(UInt16(1)) + le(UInt16(32)) + le(UInt32(image.count)) + le(UInt32(offset)))
    offset += image.count
}
images.forEach { ico.append($0) }
try ico.write(to: out.appendingPathComponent("cube-solver.ico"))

// Linux and docs.
try png(render(size: 512)).write(to: out.appendingPathComponent("cube-solver.png"))
print("icons written to \(out.path)")
