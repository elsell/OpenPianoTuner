import SwiftUI

/// The live pictures, one box for each drawing, so a new picture redraws that drawing and nothing else.
@MainActor @Observable final class Pictures {
    @MainActor @Observable final class Box {
        fileprivate(set) var picture: Picture?
    }
    /// Tells the core how much room a drawing has.
    @ObservationIgnored var placed: (DrawingName, CGSize) -> Void = { _, _ in }
    @ObservationIgnored private let boxes = Dictionary(uniqueKeysWithValues: DrawingName.allCases.map { ($0.rawValue, Box()) })
    /// A drawing can be on a tab and on the sheet over it. The newest one says how big it is.
    @ObservationIgnored private var rooms: [DrawingName: [(id: UUID, size: CGSize)]] = [:]

    func box(_ name: DrawingName) -> Box { boxes[name.rawValue]! }

    func show(_ picture: Picture) { boxes[picture.drawing]?.picture = picture }

    /// No size means this view of the drawing has gone.
    func place(_ name: DrawingName, for id: UUID, _ size: CGSize?) {
        var all = rooms[name, default: []]
        if let size {
            if let i = all.firstIndex(where: { $0.id == id }) { all[i].size = size } else { all.append((id, size)) }
        } else {
            all.removeAll { $0.id == id }
        }
        rooms[name] = all
        placed(name, all.last?.size ?? .zero)
    }
}

/// Draws the core's strokes, which core/crates/app/src/ink.rs describes.
struct InkView: View {
    let name: DrawingName
    @Environment(Pictures.self) private var pictures
    @State private var id = UUID()
    @State private var size = CGSize.zero

    var body: some View {
        let picture = pictures.box(name).picture
        Canvas { context, _ in
            if let picture { Self.draw(picture, in: &context) }
        }
        // The core has already placed the words for this size.
        .dynamicTypeSize(.large)
        .onGeometryChange(for: CGSize.self, of: { $0.size }) { new in
            size = new
            pictures.place(name, for: id, new)
        }
        .onAppear { if size != .zero { pictures.place(name, for: id, size) } }
        .onDisappear { pictures.place(name, for: id, nil) }
    }

    private static func draw(_ picture: Picture, in context: inout GraphicsContext) {
        var pen = Reader(numbers: picture.strokes.floats)
        while let code = pen.next() {
            switch Int(code) {
            case 1:
                let ink = pen.ink(), width = pen.number(), dash = pen.number()
                context.stroke(pen.points(), with: ink, style: StrokeStyle(lineWidth: width, lineCap: .round, lineJoin: .round, dash: dash > 0 ? [dash] : []))
            case 2:
                let ink = pen.ink(), box = pen.box()
                context.fill(Path(roundedRect: box, cornerRadius: pen.number()), with: ink)
            case 3:
                let ink = pen.ink(), width = pen.number(), box = pen.box()
                context.stroke(Path(roundedRect: box, cornerRadius: pen.number()), with: ink, lineWidth: width)
            case 4:
                let ink = pen.ink()
                context.fill(pen.circle(), with: ink)
            case 5:
                let ink = pen.ink(), width = pen.number()
                context.stroke(pen.circle(), with: ink, lineWidth: width)
            case 6:
                let colour = pen.colour(), role = TypeRole(rawValue: Int(pen.number())) ?? .chart
                _ = pen.number() // the size the web draws this role at
                let point = pen.point(), anchor = pen.point(), word = Int(pen.number())
                guard picture.words.indices.contains(word) else { return }
                context.draw(Text(picture.words[word]).font(role.font).foregroundStyle(colour), at: point, anchor: UnitPoint(x: anchor.x, y: anchor.y))
            case 7:
                let ink = pen.ink()
                var shape = pen.points()
                shape.closeSubpath()
                context.fill(shape, with: ink)
            case 8:
                let box = pen.box(), columns = Int(pen.number()), rows = Int(pen.number())
                if let image = heatMap(pen.take(columns * rows), columns, rows, Palette.accent.resolve(in: context.environment)) {
                    context.draw(Image(decorative: image, scale: 1).interpolation(.low), in: box)
                }
            default:
                return // a newer core than this app; there is no telling where the next stroke starts
            }
        }
    }

    /// Heats come column by column from the bottom, and an image is written row by row from the top.
    private static func heatMap(_ heats: ArraySlice<Float>, _ columns: Int, _ rows: Int, _ colour: Color.Resolved) -> CGImage? {
        guard columns > 0, rows > 0, heats.count == columns * rows, let space = CGColorSpace(name: CGColorSpace.sRGB) else { return nil }
        var pixels = [UInt8](repeating: 0, count: columns * rows * 4)
        for column in 0..<columns {
            for row in 0..<rows {
                let heat = min(1, max(0, heats[heats.startIndex + column * rows + row]))
                let at = ((rows - 1 - row) * columns + column) * 4
                pixels[at] = UInt8(min(1, max(0, colour.red)) * heat * 255)
                pixels[at + 1] = UInt8(min(1, max(0, colour.green)) * heat * 255)
                pixels[at + 2] = UInt8(min(1, max(0, colour.blue)) * heat * 255)
                pixels[at + 3] = UInt8(heat * 255)
            }
        }
        let layout = CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue)
        guard let data = CGDataProvider(data: Data(pixels) as CFData) else { return nil }
        return CGImage(width: columns, height: rows, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: columns * 4, space: space, bitmapInfo: layout, provider: data, decode: nil, shouldInterpolate: true, intent: .defaultIntent)
    }
}

/// Reads a picture's numbers in order. A picture that ends too soon reads as zeros.
private struct Reader {
    let numbers: [Float]
    private var at = 0

    init(numbers: [Float]) { self.numbers = numbers }

    mutating func next() -> Float? {
        guard at < numbers.count else { return nil }
        defer { at += 1 }
        return numbers[at]
    }
    mutating func number() -> CGFloat { CGFloat(next() ?? 0) }
    mutating func take(_ count: Int) -> ArraySlice<Float> {
        let end = min(numbers.count, at + max(0, count))
        defer { at = end }
        return numbers[at..<end]
    }
    mutating func colour() -> Color {
        let place = Int(number()), alpha = number()
        return (Palette.all.indices.contains(place) ? Palette.all[place] : Palette.text).opacity(alpha)
    }
    mutating func ink() -> GraphicsContext.Shading { .color(colour()) }
    mutating func point() -> CGPoint { CGPoint(x: number(), y: number()) }
    mutating func box() -> CGRect { CGRect(x: number(), y: number(), width: number(), height: number()) }
    mutating func circle() -> Path {
        let middle = point(), radius = number()
        return Path(ellipseIn: CGRect(x: middle.x - radius, y: middle.y - radius, width: radius * 2, height: radius * 2))
    }
    mutating func points() -> Path {
        var path = Path()
        let count = Int(number())
        for i in 0..<max(0, min(count, numbers.count)) {
            if i == 0 { path.move(to: point()) } else { path.addLine(to: point()) }
        }
        return path
    }
}
