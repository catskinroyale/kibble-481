// Draws Kibble-481's icons from type, in the app's palette and its wordmark's typeface
// (Michroma, SIL OFL, assets/fonts): the app icon for macOS (a rounded square inset on
// Apple's grid) and Windows (the same, nearly full bleed), and the .kibble document icon
// (a page with its corner folded over). Writes 1024-pixel PNGs; the bundle scripts and
// tools/make_icons.sh make the .icns and .ico files from them.
//
//   swift tools/make_icons.swift <out-dir>

import AppKit
import CoreText

let root = URL(fileURLWithPath: CommandLine.arguments[0]).deletingLastPathComponent().deletingLastPathComponent()
let out = URL(fileURLWithPath: CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "packaging")

let fontURL = root.appendingPathComponent("assets/fonts/Michroma-Regular.ttf") as CFURL
CTFontManagerRegisterFontsForURL(fontURL, .process, nil)

func rgb(_ hex: UInt32, _ a: CGFloat = 1) -> CGColor {
    CGColor(srgbRed: CGFloat((hex >> 16) & 0xFF) / 255, green: CGFloat((hex >> 8) & 0xFF) / 255, blue: CGFloat(hex & 0xFF) / 255, alpha: a)
}

// the neon-noir palette: night, violet haze, neon cyan and magenta
let night = rgb(0x0A0C17), haze = rgb(0x2E1245), cyan = rgb(0x22D3FF), pink = rgb(0xFF3FA4), paper = rgb(0x151829)

func font(_ size: CGFloat) -> CTFont { CTFontCreateWithName("Michroma" as CFString, size, nil) }

/// A line of text, tracked, its ink centred on (x, y).
func text(_ c: CGContext, _ s: String, size: CGFloat, tracking: CGFloat, color: CGColor, x: CGFloat, y: CGFloat, glow: CGFloat) {
    let attrs: [NSAttributedString.Key: Any] = [
        NSAttributedString.Key(kCTFontAttributeName as String): font(size),
        NSAttributedString.Key(kCTForegroundColorAttributeName as String): color,
        NSAttributedString.Key(kCTKernAttributeName as String): tracking,
    ]
    let line = CTLineCreateWithAttributedString(NSAttributedString(string: s, attributes: attrs))
    c.saveGState()
    c.textMatrix = .identity
    // the letters' ink measured from the origin (the tracking after the last isn't ink)
    c.textPosition = .zero
    let ink = CTLineGetImageBounds(line, c)
    c.textPosition = CGPoint(x: x - ink.midX, y: y - ink.midY)
    if glow > 0 {
        // two passes: a wide soft bloom, then a tight halo, then the letters crisp
        c.setShadow(offset: .zero, blur: glow * 2.2, color: color.copy(alpha: 0.55))
        CTLineDraw(line, c)
        c.textPosition = CGPoint(x: x - ink.midX, y: y - ink.midY)
        c.setShadow(offset: .zero, blur: glow * 0.7, color: color.copy(alpha: 0.9))
        CTLineDraw(line, c)
        c.textPosition = CGPoint(x: x - ink.midX, y: y - ink.midY)
        c.setShadow(offset: .zero, blur: 0, color: nil)
    }
    CTLineDraw(line, c)
    c.restoreGState()
}

func canvas(_ size: Int, _ draw: (CGContext) -> Void) -> CGImage {
    let c = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0,
                      space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    c.setAllowsAntialiasing(true)
    c.setShouldSmoothFonts(true)
    draw(c)
    return c.makeImage()!
}

func save(_ img: CGImage, _ name: String) {
    let rep = NSBitmapImageRep(cgImage: img)
    try! rep.representation(using: .png, properties: [:])!.write(to: out.appendingPathComponent(name))
    print(out.appendingPathComponent(name).path)
}

/// The night sky: deep blue-black falling to violet haze at the foot, a faint glow on the
/// horizon, and rain.
func sky(_ c: CGContext, _ r: CGRect) {
    let g = CGGradient(colorsSpace: nil, colors: [night, rgb(0x15122A), haze] as CFArray, locations: [0, 0.55, 1])!
    c.drawLinearGradient(g, start: CGPoint(x: r.midX, y: r.maxY), end: CGPoint(x: r.midX, y: r.minY), options: [])
    let glow = CGGradient(colorsSpace: nil, colors: [pink.copy(alpha: 0.28)!, pink.copy(alpha: 0)!] as CFArray, locations: [0, 1])!
    c.drawRadialGradient(glow, startCenter: CGPoint(x: r.midX, y: r.minY + r.height * 0.18), startRadius: 0,
                         endCenter: CGPoint(x: r.midX, y: r.minY + r.height * 0.18), endRadius: r.width * 0.62, options: [])
    // rain: thin slanted streaks, a few cyan, one magenta
    let streaks: [(CGFloat, CGFloat, CGFloat, CGColor)] = [
        (0.20, 0.96, 0.11, cyan), (0.47, 0.93, 0.07, cyan), (0.66, 0.97, 0.10, pink), (0.88, 0.94, 0.12, cyan),
        (0.14, 0.23, 0.10, pink), (0.38, 0.19, 0.07, cyan), (0.67, 0.22, 0.09, cyan), (0.90, 0.24, 0.11, cyan),
    ]
    c.setLineCap(.round)
    for (x, y, len, col) in streaks {
        c.setStrokeColor(col.copy(alpha: 0.35)!)
        c.setLineWidth(r.width * 0.007)
        let a = CGPoint(x: r.minX + r.width * x, y: r.minY + r.height * y)
        c.move(to: a)
        c.addLine(to: CGPoint(x: a.x - r.width * len * 0.18, y: a.y - r.height * len))
        c.strokePath()
    }
}

/// The mark: KIBBLE tracked wide in cyan over a large 481 in magenta, with a neon rule
/// between, centred in `r`.
func mark(_ c: CGContext, _ r: CGRect) {
    let w = r.width
    text(c, "KIBBLE", size: w * 0.118, tracking: w * 0.022, color: cyan, x: r.midX, y: r.minY + r.height * 0.70, glow: w * 0.018)
    c.saveGState()
    c.setShadow(offset: .zero, blur: w * 0.03, color: pink)
    c.setFillColor(pink)
    c.fill(CGRect(x: r.midX - w * 0.30, y: r.minY + r.height * 0.585, width: w * 0.60, height: w * 0.012))
    c.restoreGState()
    text(c, "481", size: w * 0.255, tracking: w * 0.004, color: pink, x: r.midX, y: r.minY + r.height * 0.36, glow: w * 0.03)
}

/// The app icon: the sky and the mark in a rounded square, `inset` from the edge.
func appIcon(inset: CGFloat, radius: CGFloat) -> CGImage {
    canvas(1024) { c in
        let r = CGRect(x: inset, y: inset, width: 1024 - 2 * inset, height: 1024 - 2 * inset)
        let shape = CGPath(roundedRect: r, cornerWidth: r.width * radius, cornerHeight: r.width * radius, transform: nil)
        // a soft drop shadow beneath, as macOS icons have
        c.saveGState()
        c.setShadow(offset: CGSize(width: 0, height: -10), blur: 28, color: rgb(0x000000, 0.45))
        c.addPath(shape)
        c.setFillColor(night)
        c.fillPath()
        c.restoreGState()
        c.saveGState()
        c.addPath(shape)
        c.clip()
        sky(c, r)
        mark(c, r)
        c.restoreGState()
        // a hairline rim of light
        c.addPath(shape)
        c.setStrokeColor(rgb(0xFFFFFF, 0.10))
        c.setLineWidth(3)
        c.strokePath()
    }
}

/// The document icon: a dark page with its top corner folded, the mark small at its
/// heart and ".kibble" at its foot.
func docIcon() -> CGImage {
    canvas(1024) { c in
        let (w, h): (CGFloat, CGFloat) = (700, 900)
        let page = CGRect(x: (1024 - w) / 2, y: (1024 - h) / 2, width: w, height: h)
        let fold: CGFloat = 190, round: CGFloat = 36
        let p = CGMutablePath()
        p.move(to: CGPoint(x: page.minX + round, y: page.minY))
        p.addLine(to: CGPoint(x: page.maxX - round, y: page.minY))
        p.addQuadCurve(to: CGPoint(x: page.maxX, y: page.minY + round), control: CGPoint(x: page.maxX, y: page.minY))
        p.addLine(to: CGPoint(x: page.maxX, y: page.maxY - fold))
        p.addLine(to: CGPoint(x: page.maxX - fold, y: page.maxY))
        p.addLine(to: CGPoint(x: page.minX + round, y: page.maxY))
        p.addQuadCurve(to: CGPoint(x: page.minX, y: page.maxY - round), control: CGPoint(x: page.minX, y: page.maxY))
        p.addLine(to: CGPoint(x: page.minX, y: page.minY + round))
        p.addQuadCurve(to: CGPoint(x: page.minX + round, y: page.minY), control: CGPoint(x: page.minX, y: page.minY))
        p.closeSubpath()
        c.saveGState()
        c.setShadow(offset: CGSize(width: 0, height: -8), blur: 24, color: rgb(0x000000, 0.4))
        c.addPath(p)
        c.setFillColor(paper)
        c.fillPath()
        c.restoreGState()
        c.saveGState()
        c.addPath(p)
        c.clip()
        sky(c, page)
        // the mark in a square at the page's heart
        // (small enough to clear the folded corner)
        let s = page.width * 0.78
        mark(c, CGRect(x: page.midX - s / 2, y: page.minY + page.height * 0.30, width: s, height: s))
        // the extension, on a band at the foot
        c.setFillColor(rgb(0x000000, 0.35))
        c.fill(CGRect(x: page.minX, y: page.minY, width: page.width, height: page.height * 0.17))
        text(c, ".KIBBLE", size: page.width * 0.105, tracking: page.width * 0.012, color: rgb(0xE8ECFF), x: page.midX, y: page.minY + page.height * 0.085, glow: 0)
        c.restoreGState()
        // the folded corner: the page's back, lit, casting a little shadow
        let flap = CGMutablePath()
        flap.move(to: CGPoint(x: page.maxX - fold, y: page.maxY))
        flap.addLine(to: CGPoint(x: page.maxX - fold, y: page.maxY - fold + round))
        flap.addQuadCurve(to: CGPoint(x: page.maxX - fold + round, y: page.maxY - fold), control: CGPoint(x: page.maxX - fold, y: page.maxY - fold))
        flap.addLine(to: CGPoint(x: page.maxX, y: page.maxY - fold))
        flap.closeSubpath()
        c.saveGState()
        c.setShadow(offset: CGSize(width: -6, height: -6), blur: 14, color: rgb(0x000000, 0.5))
        c.addPath(flap)
        c.setFillColor(rgb(0x3A2D5C))
        c.fillPath()
        c.restoreGState()
        // an edge of neon round the page
        c.addPath(p)
        c.setStrokeColor(cyan.copy(alpha: 0.35)!)
        c.setLineWidth(4)
        c.strokePath()
    }
}

try? FileManager.default.createDirectory(at: out, withIntermediateDirectories: true)
// macOS: the icon grid's 824-pixel rounded square in 1024
save(appIcon(inset: 100, radius: 0.225), "icon_1024.png")
// Windows: nearly the full square, corners less round
save(appIcon(inset: 24, radius: 0.16), "icon_windows_1024.png")
save(docIcon(), "kibble_doc_1024.png")
