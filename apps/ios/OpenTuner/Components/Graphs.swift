import SwiftUI

/// The graphs of a screen: a row of names, and under it pages to swipe through, with as many graphs in view as the room takes.
struct GraphsView: View {
    let n: GraphsNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @Environment(\.window) private var window
    @Environment(\.accessibilityReduceMotion) private var still
    /// The first column in view, as the finger moves it. Nothing until the pages stand where they should.
    @State private var turned: Int?
    /// A finger moved the pages, and nothing else did.
    @State private var swiped = false
    @State private var position = ScrollPosition(idType: Int.self)
    @State private var room = CGSize.zero

    var body: some View {
        VStack(spacing: 0) {
            names
            pages
        }
        .frame(minHeight: window.isShort ? 128 : 168, idealHeight: 260, maxHeight: .infinity)
    }

    private var graphs: [GraphNode] { n.children.compactMap { if case .graph(let g) = $0 { g } else { nil } } }
    /// What decides where the pages stand.
    private struct Goal: Equatable {
        let at: Int
        let grid: Grid
        let room: CGSize
    }
    private func place(of name: String) -> Int { graphs.firstIndex { $0.name == name } ?? 0 }

    /// Each graph needs about a phone's width, and a drawing two fingers tall.
    private struct Grid: Equatable {
        let columns, rows, count: Int
        let width: CGFloat
        static let gap = Space.xl.points

        init(room: CGSize, big: Bool, count: Int) {
            columns = big ? 1 : max(1, Int(room.width / 300))
            rows = big ? 1 : max(1, Int(room.height / 180))
            width = max(0, (room.width - CGFloat(columns - 1) * Self.gap) / CGFloat(columns))
            self.count = (count + rows - 1) / rows
        }
        var step: CGFloat { width + Self.gap }
        var alone: Bool { columns * rows == 1 }
        /// The first column in view, when `place` columns are out of sight on the left.
        func first(at place: Int, _ rightToLeft: Bool) -> Int { max(0, rightToLeft ? count - columns - place : place) }
        /// The column that stands on the left when `first` is the first in view.
        func leftmost(_ first: Int, _ rightToLeft: Bool) -> Int { rightToLeft ? min(count, first + columns) - 1 : first }
        func shows(_ i: Int, from first: Int) -> Bool { (first..<first + columns).contains(i / rows) }
        /// The least the pages have to move for graph `i` to be in view.
        func reach(_ i: Int, from first: Int) -> Int { min(i / rows, max(first, i / rows - columns + 1)) }
    }
    private var at: Int { place(of: live.text(n.value)) }
    private var first: Int { turned ?? grid.reach(at, from: 0) }
    private var grid: Grid { Grid(room: room, big: live.bool(n.big), count: graphs.count) }

    private var names: some View {
        let grid = grid, first = first
        return ScrollViewReader { row in
            ScrollView(.horizontal) {
                HStack(spacing: 0) {
                    ForEach(Array(graphs.enumerated()), id: \.offset) { i, graph in
                        let here = grid.shows(i, from: first)
                        Button { model.act(n.show.with("value", .text(graph.name))) } label: {
                            Text(live[graph.title])
                                .font(TypeRole.label.font)
                                .foregroundStyle(here ? Palette.accent : Palette.textMuted)
                                .padding(.horizontal, Space.s.points)
                                .frame(minHeight: window.isShort ? 32 : 38)
                                .contentShape(.rect)
                        }
                        .buttonStyle(.plain)
                        .accessibilityAddTraits(here ? .isSelected : [])
                        .id(i)
                    }
                }
                .padding(.horizontal, Space.xs.points)
            }
            .scrollIndicators(.hidden)
            // The names fade out where there are more of them.
            .mask {
                HStack(spacing: 0) {
                    LinearGradient(colors: [.clear, .black], startPoint: .leading, endPoint: .trailing).frame(width: Space.m.points)
                    Rectangle()
                    LinearGradient(colors: [.black, .clear], startPoint: .leading, endPoint: .trailing).frame(width: Space.xl.points)
                }
            }
            .padding(.horizontal, -Space.s.points)
            .task(id: first * grid.rows) {
                withAnimation(still ? nil : .snappy) { row.scrollTo(first * grid.rows, anchor: .center) }
                do { try await Task.sleep(for: .milliseconds(500)) } catch { return }
                row.scrollTo(first * grid.rows, anchor: .center) // the row may not have been laid out the first time
            }
        }
        .fixedSize(horizontal: false, vertical: true)
        .dynamicTypeSize(...DynamicTypeSize.xxxLarge)
        .sensoryFeedback(.selection, trigger: first)
    }

    private var pages: some View {
        let grid = grid, first = first, at = at, big = live.bool(n.big), zoomed = live.text(n.zoomed), rightToLeft = live.rightToLeft
        return ScrollView(.horizontal) {
            HStack(spacing: Grid.gap) {
                ForEach(rightToLeft ? (0..<grid.count).reversed() : Array(0..<grid.count), id: \.self) { column in
                    VStack(spacing: Space.m.points) {
                        // Only what is in view, or one swipe from it, is there to be drawn.
                        if room != .zero, (first - 1...first + grid.columns).contains(column) {
                            ForEach(column * grid.rows..<(column + 1) * grid.rows, id: \.self) { i in
                                if graphs.indices.contains(i) {
                                    GraphView(n: graphs[i], big: big, alone: grid.alone, size: n.size, whole: n.whole)
                                        .environment(\.zoomed, zoomed == graphs[i].name)
                                } else {
                                    Color.clear
                                }
                            }
                        }
                    }
                    .environment(\.layoutDirection, live.direction)
                    .frame(width: grid.width, height: room.height)
                    .accessibilityHidden(!grid.shows(column * grid.rows, from: first))
                }
            }
            .scrollTargetLayout()
        }
        // Where words run from right to left, so do the pages, in an order of their own: a scroll view that is turned around loses its place.
        .environment(\.layoutDirection, .leftToRight)
        .scrollIndicators(.hidden)
        .scrollTargetBehavior(.viewAligned(limitBehavior: .alwaysByOne))
        .scrollPosition($position)
        // While a graph is zoomed in, a finger moves the picture.
        .scrollDisabled(!zoomed.isEmpty)
        .onScrollGeometryChange(for: Int.self, of: { grid.width > 0 ? grid.first(at: Int((($0.contentOffset.x + $0.contentInsets.leading) / grid.step).rounded()), rightToLeft) : 0 }) {
            if turned != nil || grid.shows(at, from: $1) { turned = $1 }
        }
        .onScrollPhaseChange { _, phase in
            if phase == .interacting { swiped = true }
            guard phase == .idle else { return }
            if swiped, let turned, !grid.shows(at, from: turned), graphs.indices.contains(turned * grid.rows) {
                model.act(n.show.with("value", .text(graphs[turned * grid.rows].name)))
            }
            swiped = false
        }
        .onChange(of: Goal(at: at, grid: grid, room: room), initial: true) { old, new in
            let animated = !still && old.grid == new.grid && old.room == new.room && old.at != new.at
            guard !animated || !new.grid.shows(at, from: self.first) else { return }
            withAnimation(animated ? .snappy : nil) { go(to: new.grid.reach(at, from: self.first)) }
        }
        // A scroll view can forget where it was sent while it was being laid out, so look again once it has settled.
        .task(id: Goal(at: at, grid: grid, room: room)) {
            for wait in [450, 600] {
                do { try await Task.sleep(for: .milliseconds(wait)) } catch { return }
                if !swiped, turned.map({ !grid.shows(at, from: $0) }) ?? true { go(to: grid.reach(at, from: turned ?? 0)) }
            }
        }
        // The pages are as tall as their room, which can't be asked of the scroll view: that is as tall as its pages. Without the
        // zeros the room could grow but never get smaller again.
        .frame(minWidth: 0, maxWidth: .infinity, minHeight: 0, maxHeight: .infinity)
        .onGeometryChange(for: CGSize.self, of: { $0.size }) { room = $0 }
    }
    private func go(to column: Int) { if room != .zero { position.scrollTo(id: grid.leftmost(column, live.rightToLeft), anchor: .leading) } }
}

/// One of the graphs, with what it says now and the buttons that make it larger or show it whole.
private struct GraphView: View {
    let n: GraphNode
    let big, alone: Bool
    let size, whole: ActionCall
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @Environment(\.zoomed) private var zoomed

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: Space.s.points) {
                // Where only one shows, the row of names says which.
                if !alone { Text(live[n.title]).foregroundStyle(Palette.text).layoutPriority(1).accessibilityAddTraits(.isHeader) }
                if let detail = n.detail { Text(live[detail]).monospacedDigit().foregroundStyle(Palette.textMuted).lineLimit(2).minimumScaleFactor(0.8) }
                Spacer(minLength: 0)
                if zoomed { button(.whole, live.words(.whole)) { model.act(whole) } }
                button(big ? .smaller : .larger, live.words(big ? .smaller : .larger, ["graph": live[n.title]])) { model.act(size.with("value", .text(n.name))) }
            }
            .font(TypeRole.label.font)
            .dynamicTypeSize(...DynamicTypeSize.xxLarge)
            Stack(axis: .vertical, gap: Space.xs.points) { Nodes(n.children) }
                .frame(maxHeight: .infinity, alignment: .top)
        }
        .environment(\.place, .panel)
        // A drawing and a button take their own taps. One anywhere else makes the graph larger or smaller.
        .contentShape(.rect)
        .onTapGesture { model.act(size.with("value", .text(n.name))) }
    }
    private func button(_ icon: IconName, _ name: String, _ act: @escaping () -> Void) -> some View {
        Button(action: act) {
            Image(systemName: icon.symbol)
                .foregroundStyle(Palette.textSecondary)
                .frame(width: Touch.least * 0.8, height: 32)
                .contentShape(Rectangle().inset(by: -6))
        }
        .buttonStyle(.plain)
        .accessibilityLabel(name)
    }
}

extension EnvironmentValues {
    /// The graph around a drawing is zoomed in, so a finger moves the picture.
    @Entry var zoomed = false
}

/// How a drawing is brought closer, around where, and how far it moved, in its own points.
struct Zoom {
    var by: CGFloat = 1
    let at: CGPoint
    let moved: CGPoint
}

/// Two fingers bring a drawing closer and move it. A page that can be swiped doesn't get to take them.
struct PinchToZoom: UIGestureRecognizerRepresentable {
    let zoom: (Zoom) -> Void

    final class Pinch: UIPinchGestureRecognizer {
        override func canBePrevented(by other: UIGestureRecognizer) -> Bool { false }
    }
    final class Last {
        var at = CGPoint.zero
        var fingers = 0
    }
    func makeCoordinator(converter: CoordinateSpaceConverter) -> Last { Last() }
    func makeUIGestureRecognizer(context: Context) -> Pinch { Pinch() }
    func handleUIGestureRecognizerAction(_ pinch: Pinch, context: Context) {
        let last = context.coordinator, at = context.converter.localLocation
        if pinch.state == .changed, pinch.numberOfTouches == last.fingers {
            zoom(Zoom(by: pinch.scale, at: at, moved: CGPoint(x: at.x - last.at.x, y: at.y - last.at.y)))
        }
        // With a finger more or less the middle is somewhere else, and that is no move.
        (last.at, last.fingers, pinch.scale) = (at, pinch.numberOfTouches, 1)
    }
}

/// One finger moves a drawing that is zoomed in, and so do two on a trackpad.
struct DragToMove: UIGestureRecognizerRepresentable {
    let enabled: Bool
    let zoom: (Zoom) -> Void

    func makeCoordinator(converter: CoordinateSpaceConverter) -> PinchToZoom.Last { PinchToZoom.Last() }
    func makeUIGestureRecognizer(context: Context) -> UIPanGestureRecognizer {
        let pan = UIPanGestureRecognizer()
        pan.maximumNumberOfTouches = 1
        pan.allowedScrollTypesMask = .all
        pan.isEnabled = enabled
        return pan
    }
    func updateUIGestureRecognizer(_ pan: UIPanGestureRecognizer, context: Context) { pan.isEnabled = enabled }
    func handleUIGestureRecognizerAction(_ pan: UIPanGestureRecognizer, context: Context) {
        let moved = pan.translation(in: pan.view)
        if pan.state == .changed { zoom(Zoom(at: context.converter.localLocation, moved: moved)) }
        pan.setTranslation(.zero, in: pan.view)
    }
}
