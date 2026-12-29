// Makes the pictures for the stores from plain screenshots, on a Mac:
//
//     swift scripts/store_pictures.swift <folder>
//
// The folder has `android` and `ios` in it, each with the files named in `shots` as PNG, and
// `en/ios` with the same in English.
import AppKit

/// The file, and what stands above it in Polish and in English.
let shots = [
    ("pulpit", "Zobacz, ile naprawdę\noszczędzasz", "See what you\nreally save"),
    ("tankowanie", "Wpis po tankowaniu\nw kilka sekund", "Log a refuel\nin seconds"),
    ("historia", "Każde tankowanie\ni jego wynik", "Every refuel\nand its result"),
    ("statystyki", "Kiedy instalacja\nsię zwróci", "When your LPG\npays for itself"),
    ("ciemny", "Czytelnie\ntakże w nocy", "Easy to read\nat night too"),
]
/// From, to, the size, and how much of the top belongs to the phone, as a part of the width.
let kinds: [(String, String, CGFloat, CGFloat, CGFloat)] = [
    ("android", "android", 1080, 1920, 0.13), ("ios", "ios", 1320, 2868, 0.14), ("ios", "ios-6.3", 1206, 2622, 0.14),
    ("en/ios", "en/ios", 1320, 2868, 0.14), ("en/ios", "en/ios-6.3", 1206, 2622, 0.14),
]

let root = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
let store = root.appendingPathComponent("docs/sklep")
let green = NSColor(srgbRed: 0x0A / 255, green: 0x3A / 255, blue: 0x2A / 255, alpha: 1)
let yellow = NSColor(srgbRed: 1, green: 0xDD / 255, blue: 0x1F / 255, alpha: 1)
let cream = NSColor(srgbRed: 0xF7 / 255, green: 0xF5 / 255, blue: 0xE9 / 255, alpha: 1)
for file in ["BarlowCondensed-Bold", "Barlow-Medium"] {
    CTFontManagerRegisterFontsForURL(root.appendingPathComponent("assets/fonts/\(file).ttf") as CFURL, .process, nil)
}

/// Draws a picture without transparency, as the stores want it. Its origin is at the bottom left.
func picture(_ path: String, _ width: CGFloat, _ height: CGFloat, _ draw: (CGContext) -> Void) throws {
    let context = CGContext(
        data: nil, width: Int(width), height: Int(height), bitsPerComponent: 8, bytesPerRow: 0,
        space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue
    )!
    context.interpolationQuality = .high
    NSGraphicsContext.current = NSGraphicsContext(cgContext: context, flipped: false)
    context.setFillColor(green.cgColor)
    context.fill(CGRect(x: 0, y: 0, width: width, height: height))
    draw(context)
    let file = store.appendingPathComponent(path)
    try FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
    try NSBitmapImageRep(cgImage: context.makeImage()!).representation(using: .png, properties: [:])!.write(to: file)
}

func write(_ text: String, _ font: String, _ size: CGFloat, _ color: NSColor, in place: CGRect, centered: Bool) {
    let style = NSMutableParagraphStyle()
    style.alignment = centered ? .center : .left
    style.lineHeightMultiple = 0.9
    let drawn = NSAttributedString(string: text, attributes: [
        .font: NSFont(name: font, size: size)!, .foregroundColor: color, .paragraphStyle: style,
    ])
    let height = drawn.boundingRect(with: place.size, options: .usesLineFragmentOrigin).height
    drawn.draw(in: place.insetBy(dx: 0, dy: (place.height - height) / 2))
}

func image(_ file: URL) -> CGImage? {
    NSImage(contentsOf: file)?.cgImage(forProposedRect: nil, context: nil, hints: nil)
}

let folder = URL(fileURLWithPath: CommandLine.arguments[1])
for (from, to, width, height, cut) in kinds {
    for (index, (name, polish, english)) in shots.enumerated() {
        let title = from.hasPrefix("en/") ? english : polish
        guard let shot = image(folder.appendingPathComponent("\(from)/\(name).png")) else {
            print("no \(from)/\(name).png")
            continue
        }
        try picture("\(to)/\(index + 1)-\(name).png", width, height) { context in
            let head = height * 0.17
            write(title, "BarlowCondensed-Bold", width * 0.082, cream,
                  in: CGRect(x: 0, y: height - head, width: width, height: head), centered: true)
            let wide = width * 0.88
            let frame = CGRect(x: (width - wide) / 2, y: -100, width: wide, height: height - head + 100)
            context.addPath(CGPath(roundedRect: frame, cornerWidth: width * 0.05, cornerHeight: width * 0.05, transform: nil))
            context.clip()
            let tall = wide * CGFloat(shot.height) / CGFloat(shot.width)
            context.draw(shot, in: CGRect(x: frame.minX, y: frame.maxY - tall + wide * cut, width: wide, height: tall))
        }
    }
}
let icon = image(root.appendingPathComponent("assets/images/icon.png"))!
try picture("grafika-1024x500.png", 1024, 500) { context in
    context.draw(icon, in: CGRect(x: 40, y: 70, width: 380, height: 380))
    write("Zwrot LPG", "BarlowCondensed-Bold", 136, yellow, in: CGRect(x: 450, y: 220, width: 560, height: 160), centered: false)
    write("Ile oszczędza Twoja instalacja", "Barlow-Medium", 34, cream, in: CGRect(x: 454, y: 150, width: 560, height: 60), centered: false)
}
try picture("ikona-512.png", 512, 512) { $0.draw(icon, in: CGRect(x: 0, y: 0, width: 512, height: 512)) }
