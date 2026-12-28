import UIKit

/// Reads what src/ui/drawing.rs sends to the view below.
private func decode<Content: Decodable>(_ data: String) -> Content? {
    try? JSONDecoder().decode(Content.self, from: Data(data.utf8))
}

/// A color for the light and for the dark look.
struct Tint: Decodable {
    let color: UIColor

    init(from decoder: Decoder) throws {
        let pair = try decoder.singleValueContainer().decode([UInt32].self).map { hex in
            UIColor(
                red: CGFloat(hex >> 16 & 0xFF) / 255, green: CGFloat(hex >> 8 & 0xFF) / 255,
                blue: CGFloat(hex & 0xFF) / 255, alpha: 1
            )
        }
        color = UIColor { $0.userInterfaceStyle == .dark ? pair[1] : pair[0] }
    }
}

private func font(_ name: String, _ size: CGFloat, limit: CGFloat = 1.3) -> UIFont {
    let font = UIFont(name: name, size: size) ?? .systemFont(ofSize: size)
    return UIFontMetrics.default.scaledFont(for: font, maximumPointSize: size * limit)
}

struct Figure: Decodable {
    let label: String
    let text: String
    /// The unit, smaller and dimmer, after the number.
    let unit: String
    let size: CGFloat
    let color: Tint
    let unitColor: Tint
}

/// A number whose digits roll to a new value one by one, like the prices on a
/// station's sign. With reduced motion they change at once.
@objc(FigureView)
final class FigureView: UIView {
    private var figure: Figure?
    /// Where each digit was, counted from the right, when the last change began.
    private var before: [CGFloat] = []
    private var started: CFTimeInterval = 0
    private var link: CADisplayLink?

    private static let roll: CFTimeInterval = 0.56
    private static let delay: CFTimeInterval = 0.045

    @objc var data = "" {
        didSet {
            guard let figure: Figure = decode(data) else { return }
            let changed = figure.text != self.figure?.text
            if changed { before = digits(at: CACurrentMediaTime()) }
            self.figure = figure
            accessibilityLabel = figure.label
            if changed { roll() }
            setNeedsDisplay()
        }
    }

    override init(frame: CGRect) {
        super.init(frame: frame)
        isOpaque = false
        contentMode = .redraw
        isAccessibilityElement = true
        accessibilityTraits = .staticText
        registerForTraitChanges([UITraitUserInterfaceStyle.self, UITraitPreferredContentSizeCategory.self]) {
            (view: FigureView, _) in view.setNeedsDisplay()
        }
    }

    required init?(coder: NSCoder) { fatalError("FigureView is created in code") }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        // The display link keeps the view alive, so it must not outlive the screen.
        if window == nil { stop() } else if figure != nil, link == nil, started == 0 { roll() }
    }

    private func roll() {
        stop()
        guard window != nil else { return }
        started = CACurrentMediaTime()
        guard !UIAccessibility.isReduceMotionEnabled else {
            started = -.infinity
            return
        }
        let link = CADisplayLink(target: self, selector: #selector(tick))
        link.add(to: .main, forMode: .common)
        self.link = link
    }

    private func stop() {
        link?.invalidate()
        link = nil
    }

    @objc private func tick() {
        let length = Self.roll + Self.delay * Double(figure?.text.count ?? 0)
        if CACurrentMediaTime() - started > length { stop() }
        setNeedsDisplay()
    }

    /// Where each character of the number is now, from the right; a digit between
    /// two values is a fraction.
    private func digits(at time: CFTimeInterval) -> [CGFloat] {
        (figure?.text.reversed() ?? []).enumerated().map { index, character in
            guard let digit = character.wholeNumberValue else { return 0 }
            let passed = (time - started - Double(index) * Self.delay) / Self.roll
            let progress = passed >= 1 ? 1 : 1 - pow(2, -10 * max(0, passed))
            let from = index < before.count ? before[index] : 0
            return from + (CGFloat(digit) - from) * progress
        }
    }

    override func draw(_ rect: CGRect) {
        guard let figure, let context = UIGraphicsGetCurrentContext() else { return }
        func text(_ string: String, _ size: CGFloat, _ color: Tint) -> NSAttributedString {
            NSAttributedString(string: string, attributes: [
                .font: font("BarlowCondensed-Bold", size, limit: 1.25), .foregroundColor: color.color,
            ])
        }
        let unit = text(figure.unit, figure.size * 0.47, figure.unitColor)
        let cell = (0...9).map { text(String($0), figure.size, figure.color).size().width }.max() ?? 0
        let characters = figure.text.map { character in
            let drawn = text(String(character), figure.size, figure.color)
            return (character, drawn, character.isWholeNumber ? cell : drawn.size().width)
        }
        let height = text("0", figure.size, figure.color).size().height
        let gap: CGFloat = figure.unit.isEmpty ? 0 : 8
        let width = characters.map(\.2).reduce(0, +) + gap + unit.size().width
        // A long number is drawn smaller instead of being cut.
        let scale = min(1, bounds.width / max(width, 1), bounds.height / max(height, 1))
        context.translateBy(x: 0, y: (bounds.height - height * scale) / 2)
        context.scaleBy(x: scale, y: scale)

        let positions = Array(digits(at: CACurrentMediaTime()).reversed())
        var x: CGFloat = 0
        for (index, (character, drawn, advance)) in characters.enumerated() {
            if character.isWholeNumber {
                context.saveGState()
                context.clip(to: CGRect(x: x, y: 0, width: advance, height: height))
                let position = positions[index]
                for digit in Int(position.rounded(.down))...Int(position.rounded(.up)) {
                    let glyph = text(String(digit), figure.size, figure.color)
                    let offset = (CGFloat(digit) - position) * height
                    glyph.draw(at: CGPoint(x: x + (advance - glyph.size().width) / 2, y: offset))
                }
                context.restoreGState()
            } else {
                drawn.draw(at: CGPoint(x: x, y: 0))
            }
            x += advance
        }
        // On the number's baseline.
        let baseline = font("BarlowCondensed-Bold", figure.size, limit: 1.25).ascender
        let unitBaseline = font("BarlowCondensed-Bold", figure.size * 0.47, limit: 1.25).ascender
        unit.draw(at: CGPoint(x: x + gap, y: baseline - unitBaseline))
    }
}
