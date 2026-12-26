import SwiftUI

struct StatusView: View {
    let n: StatusNode
    @Environment(LiveState.self) private var live

    var body: some View {
        let tone = live.tone(n.tone).color, progress = min(1, max(0, live.number(n.progress)))
        HStack(spacing: Space.m.points) {
            ZStack {
                Circle().stroke(Palette.line, lineWidth: Measure.ringLine)
                Circle().trim(from: 0, to: progress)
                    .stroke(tone, style: StrokeStyle(lineWidth: Measure.ringLine, lineCap: .round))
                    .rotationEffect(.degrees(-90))
            }
            .frame(width: Measure.ring, height: Measure.ring)
            VStack(alignment: .leading, spacing: 0) {
                Text(live.text(n.word)).font(live.bool(n.strong) ? TypeRole.headline.font : TypeRole.body.font).foregroundStyle(tone)
                Text(live.text(n.detail)).font(TypeRole.label.font).monospacedDigit().foregroundStyle(Palette.textSecondary)
            }
            .lineLimit(1)
            .minimumScaleFactor(0.6)
            Spacer(minLength: 0)
        }
        // As tall as the button that may stand beside it, so that nothing below moves when that comes and goes.
        .frame(minHeight: Touch.least)
        .fixedSize(horizontal: false, vertical: true)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.updatesFrequently)
    }
}

struct ReadingView: View {
    let n: ReadingNode
    @Environment(LiveState.self) private var live
    @Environment(\.window) private var window

    var body: some View {
        let letter = live.text(n.letter), cents = live.text(n.cents)
        let note: Text = letter.isEmpty ? TypeRole.reading.nothing : Text(letter).font(TypeRole.note.font)
        let marks = Text(live.text(n.accidental) + live.text(n.octave)).font(TypeRole.reading.font)
        let off: Text = cents.isEmpty ? TypeRole.reading.nothing : Text(cents).font(TypeRole.reading.font).foregroundStyle(live.tone(n.centsTone).color)
        HStack(alignment: .firstTextBaseline, spacing: Space.l.points) {
            Text("\(note)\(marks)")
                .foregroundStyle(live.tone(n.noteTone).color)
                .layoutPriority(1)
            Spacer(minLength: 0)
            VStack(alignment: .trailing, spacing: 0) {
                // A dash keeps its size, so that it and the note's are a pair.
                off.fixedSize(horizontal: false, vertical: cents.isEmpty)
                Text(live.text(n.detail)).font(TypeRole.detail.font).monospacedDigit().foregroundStyle(Palette.textSecondary)
            }
        }
        .lineLimit(1)
        .minimumScaleFactor(0.4)
        .frame(minHeight: window.isShort ? Measure.leastReadingSideways : Measure.leastReading, idealHeight: TypeRole.note.points, maxHeight: TypeRole.note.points)
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(letter + live.text(n.accidental) + live.text(n.octave))
        .accessibilityValue("\(cents), \(live.text(n.detail))")
        .accessibilityAddTraits(.updatesFrequently)
        .accessibilityHidden(letter.isEmpty)
    }
}

struct DrawingView: View {
    let n: DrawingNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @Environment(\.window) private var window
    @Environment(\.zoomed) private var zoomed
    @State private var size = CGSize.zero

    var body: some View {
        let height = n.height.range(touched: n.action != nil, in: window)
        let picture = InkView(name: n.name)
            .frame(minHeight: height.least, idealHeight: height.usual, maxHeight: n.height == .fill ? .infinity : height.usual)
            .frame(maxWidth: .infinity)
            .accessibilityElement()
            .accessibilityLabel(live[n.label])
            .accessibilityIdentifier(n.name.rawValue)
            .accessibilityAddTraits(.isImage)
        if let action = n.action {
            let touched = picture
                .contentShape(.rect)
                .onGeometryChange(for: CGSize.self, of: { $0.size }) { size = $0 }
                .onTapGesture(coordinateSpace: .local) { point in
                    guard size.width > 0, size.height > 0 else { return }
                    model.act(action.with("x", .number(point.x / size.width)).with("y", .number(point.y / size.height)))
                }
            if let zoom = n.zoom {
                touched
                    .gesture(PinchToZoom { send($0, zoom) })
                    .gesture(DragToMove(enabled: zoomed) { send($0, zoom) })
            } else {
                touched
            }
        } else {
            picture
        }
    }
    private func send(_ z: Zoom, _ action: ActionCall) {
        guard size.width > 0, size.height > 0 else { return }
        model.act(action
            .with("by", .number(z.by))
            .with("x", .number(z.at.x / size.width)).with("y", .number(z.at.y / size.height))
            .with("dx", .number(z.moved.x / size.width)).with("dy", .number(z.moved.y / size.height)))
    }
}
