import UIKit

/// Keeps what the views below show, for `Drawings` in src/data/native.rs. A view
/// receives only a number from Uxide, so it receives the id of its drawing.
@objc(Drawings)
final class Drawings: NSObject {
    struct Request<Content: Decodable>: Decodable {
        let id: Int
        let drawing: Content
    }

    enum Content: Decodable {
        case drawing(Drawing)
        case figure(Figure)

        private enum Kind: String, Decodable { case drawing, figure }
        private enum Keys: String, CodingKey { case kind }

        init(from decoder: Decoder) throws {
            switch try decoder.container(keyedBy: Keys.self).decode(Kind.self, forKey: .kind) {
            case .drawing: self = .drawing(try Drawing(from: decoder))
            case .figure: self = .figure(try Figure(from: decoder))
            }
        }
    }

    static var contents: [Int: Content] = [:]

    @objc func put(_ call: UxideCall) {
        do {
            let request = try call.decode(Request<Content>.self)
            Self.contents[request.id] = request.drawing
            call.reply()
        } catch {
            call.fail("\(error)")
        }
    }

    @objc func forget(_ call: UxideCall) {
        Self.contents[call.int("id")] = nil
        call.reply()
    }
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

/// A place across the view: a share of its width and points added to it.
struct Across: Decodable {
    let share: CGFloat
    let points: CGFloat

    init(from decoder: Decoder) throws {
        let pair = try decoder.singleValueContainer().decode([CGFloat].self)
        (share, points) = (pair[0], pair[1])
    }

    func at(_ width: CGFloat) -> CGFloat { share * width + points }
}

struct Drawing: Decodable {
    struct Point: Decodable {
        let x: Across
        let y: CGFloat
    }

    struct Mark: Decodable {
        enum Kind: String, Decodable { case line, area, dot, bar, text }
        let kind: Kind
        let color: Tint
        /// Corners of a line or an area, the middle of a dot, two corners of a bar, the place of a text.
        let points: [Point]
        /// The width of a line, the radius of a dot or of a bar's corners, the size of a text.
        let size: CGFloat
        let opacity: CGFloat
        let dashed: Bool
        let text: String
        /// Where a text is from its place: -1 to the left, 0 around it, 1 to the right.
        let side: CGFloat
    }

    struct Row: Decodable {
        let color: Tint
        let label: String
        let value: String
    }

    /// A place a finger can stop at, and what it shows there.
    struct Stop: Decodable {
        let x: Across
        let marks: [Mark]
        let title: String
        let rows: [Row]
    }

    struct Card: Decodable {
        let background: Tint
        let title: Tint
        let value: Tint
    }

    let label: String
    let marks: [Mark]
    let stops: [Stop]
    let card: Card
}

private func font(_ name: String, _ size: CGFloat, limit: CGFloat = 1.3) -> UIFont {
    let font = UIFont(name: name, size: size) ?? .systemFont(ofSize: size)
    return UIFontMetrics.default.scaledFont(for: font, maximumPointSize: size * limit)
}

/// Draws the marks made in src/ui/drawing.rs. Holding a finger on it shows the values there.
@objc(DrawingView)
final class DrawingView: UIView {
    private var drawing: Drawing?
    private var stop: Int?

    @objc var value: Double = 0 {
        didSet {
            guard case .drawing(let drawing) = Drawings.contents[Int(value)] else { return }
            self.drawing = drawing
            stop = nil
            accessibilityLabel = drawing.label
            press.isEnabled = !drawing.stops.isEmpty
            setNeedsDisplay()
        }
    }

    private lazy var press = UILongPressGestureRecognizer(target: self, action: #selector(pressed))

    override init(frame: CGRect) {
        super.init(frame: frame)
        isOpaque = false
        contentMode = .redraw
        isAccessibilityElement = true
        accessibilityTraits = .image
        // Short, but long enough to leave scrolling alone.
        press.minimumPressDuration = 0.15
        addGestureRecognizer(press)
        registerForTraitChanges([UITraitUserInterfaceStyle.self, UITraitPreferredContentSizeCategory.self]) {
            (view: DrawingView, _) in view.setNeedsDisplay()
        }
    }

    required init?(coder: NSCoder) { fatalError("DrawingView is created in code") }

    @objc private func pressed() {
        guard let drawing, press.state == .began || press.state == .changed else {
            stop = nil
            return setNeedsDisplay()
        }
        let x = press.location(in: self).x
        let nearest = drawing.stops.indices.min {
            abs(drawing.stops[$0].x.at(bounds.width) - x) < abs(drawing.stops[$1].x.at(bounds.width) - x)
        }
        if nearest != stop {
            stop = nearest
            UISelectionFeedbackGenerator().selectionChanged()
            setNeedsDisplay()
        }
    }

    override func draw(_ rect: CGRect) {
        guard let drawing, let context = UIGraphicsGetCurrentContext() else { return }
        drawing.marks.forEach { draw($0, context) }
        if let stop, drawing.stops.indices.contains(stop) {
            drawing.stops[stop].marks.forEach { draw($0, context) }
            draw(drawing.stops[stop], drawing.card)
        }
    }

    private func draw(_ mark: Drawing.Mark, _ context: CGContext) {
        let points = mark.points.map { CGPoint(x: $0.x.at(bounds.width), y: $0.y) }
        guard let first = points.first, let last = points.last else { return }
        let color = mark.color.color.withAlphaComponent(mark.opacity)
        color.set()
        switch mark.kind {
        case .line, .area:
            let path = UIBezierPath()
            path.move(to: first)
            points.dropFirst().forEach(path.addLine)
            if mark.kind == .area {
                path.close()
                path.fill()
            } else {
                path.lineWidth = mark.size
                path.lineJoinStyle = .round
                path.lineCapStyle = mark.dashed ? .butt : .round
                if mark.dashed { path.setLineDash([4, 4], count: 2, phase: 0) }
                path.stroke()
            }
        case .dot:
            context.fillEllipse(in: CGRect(origin: first, size: .zero).insetBy(dx: -mark.size, dy: -mark.size))
        case .bar:
            let bar = CGRect(
                x: min(first.x, last.x), y: min(first.y, last.y),
                width: abs(last.x - first.x), height: abs(last.y - first.y)
            )
            UIBezierPath(roundedRect: bar, cornerRadius: min(mark.size, bar.width / 2, bar.height / 2)).fill()
        case .text:
            let text = NSAttributedString(
                string: mark.text, attributes: [.font: font("Barlow-Regular", mark.size), .foregroundColor: color]
            )
            let size = text.size()
            let x = first.x + (mark.side - 1) / 2 * size.width
            text.draw(at: CGPoint(x: min(max(x, 0), max(0, bounds.width - size.width)), y: first.y - size.height / 2))
        }
    }

    private func draw(_ stop: Drawing.Stop, _ card: Drawing.Card) {
        func text(_ string: String, _ name: String, _ color: UIColor) -> NSAttributedString {
            NSAttributedString(string: string, attributes: [.font: font(name, 13), .foregroundColor: color])
        }
        let title = text(stop.title, "Barlow-Regular", card.title.color)
        let rows = stop.rows.map { row in
            (row.color.color, text(row.label, "Barlow-Regular", card.title.color),
             text(row.value, "Barlow-Medium", card.value.color))
        }
        let line = title.size().height + 3
        let content = rows.map { 14 + $0.1.size().width + 16 + $0.2.size().width }.max() ?? 0
        let size = CGSize(width: max(title.size().width, content) + 20, height: line * CGFloat(rows.count + 1) + 13)
        let x = min(max(0, stop.x.at(bounds.width) - size.width / 2), max(0, bounds.width - size.width))
        card.background.color.setFill()
        UIBezierPath(roundedRect: CGRect(origin: CGPoint(x: x, y: 0), size: size), cornerRadius: 8).fill()
        title.draw(at: CGPoint(x: x + 10, y: 8))
        for (index, (color, label, value)) in rows.enumerated() {
            let y = 8 + line * CGFloat(index + 1)
            color.setFill()
            UIBezierPath(roundedRect: CGRect(x: x + 10, y: y + line / 2 - 5, width: 8, height: 8), cornerRadius: 2).fill()
            label.draw(at: CGPoint(x: x + 24, y: y))
            value.draw(at: CGPoint(x: x + size.width - 10 - value.size().width, y: y))
        }
    }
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

    @objc var value: Double = 0 {
        didSet {
            guard case .figure(let figure) = Drawings.contents[Int(value)] else { return }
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
