import SwiftUI

/// Every component the catalogue has. No default, so a new one stops the build until it is drawn.
struct NodeView: View {
    let node: ScreenNode

    var body: some View {
        switch node {
        case .row(let n): RowView(n: n)
        case .split(let n): SplitView(n: n)
        case .panel(let n): PanelView(n: n)
        case .section(let n): SectionView(n: n)
        case .text(let n): WordsView(n: n)
        case .stat(let n): StatView(n: n)
        case .badge(let n): BadgeView(n: n)
        case .banner(let n): BannerView(n: n)
        case .empty(let n): EmptyPlaceView(n: n)
        case .button(let n): ButtonView(n: n)
        case .choice(let n): ChoiceView(n: n)
        case .toggle(let n): ToggleView(n: n)
        case .slider(let n): SliderView(n: n)
        case .numberField(let n): NumberFieldView(n: n)
        case .textField(let n): TextFieldView(n: n)
        case .dateField(let n): DateFieldView(n: n)
        case .link(let n): LinkView(n: n)
        case .list(let n): ListView(n: n)
        case .groupedList(let n): GroupedListView(n: n)
        case .photos(let n): PhotosView(n: n)
        case .status(let n): StatusView(n: n)
        case .reading(let n): ReadingView(n: n)
        case .graphs(let n): GraphsView(n: n)
        case .graph: EmptyView() // `graphs` draws these itself
        case .drawing(let n): DrawingView(n: n)
        }
    }
}

/// The nodes that show right now, one after another.
struct Nodes: View {
    let nodes: [ScreenNode]
    @Environment(LiveState.self) private var live
    @Environment(\.place) private var place
    @Environment(\.aside) private var aside
    @Environment(\.window) private var window

    init(_ nodes: [ScreenNode]) { self.nodes = nodes }

    var body: some View {
        ForEach(nodes.filter { $0.shows(live) && !aside.contains($0.id) }) { node in
            if place == .form { NodeView(node: node) } else { NodeView(node: node).layoutValue(key: Grow.self, value: grow(node)) }
        }
    }
    /// One above the other, a panel whose own drawing has stepped aside leaves the spare height to the others.
    private func grow(_ node: ScreenNode) -> Double {
        if case .panel(let panel) = node, !window.isWide {
            let growing = panel.children.filter { $0.shows(live) && $0.base.grow != nil }
            if !growing.isEmpty, growing.allSatisfy({ aside.contains($0.id) }) { return 0 }
        }
        return node.grow(in: place, live)
    }
}

/// Where a component is, which decides how the platform draws it: a button in a form is a row, and in a toolbar it is a symbol.
enum Place {
    case toolbar, bar, side, screen, panel, row, form, formRow
}
extension EnvironmentValues {
    @Entry var place = Place.toolbar
    /// Scrolls the form a control is in.
    @Entry var form: ScrollViewProxy?
    /// Keys without a modifier press the buttons of the bar. Not where words are typed, which have spaces in them.
    @Entry var barHasKeys = true
    /// The ids of the parts that have stepped aside, on a screen that has no room for all of it.
    @Entry var aside: Set<String> = []
}

extension ScreenNode {
    @MainActor func shows(_ live: LiveState) -> Bool { base.visible?.holds(live) ?? true }

    @MainActor func grow(in place: Place, _ live: LiveState) -> Double {
        if let grow = base.grow { return grow }
        switch self {
        case .button(let n) where place == .bar && live[n.fill]: return 1
        // A long list takes the room there is, and scrolls in it.
        case .choice(let n) where place == .panel && n.style == .list: return 1
        default: return 0
        }
    }

    /// The parts straight inside this one.
    private var inside: [ScreenNode] {
        switch self {
        case .split(let n): n.first + n.second
        case .panel(let n): n.children
        default: []
        }
    }
    /// There is a graph in it that fills its place.
    @MainActor private func isBig(_ live: LiveState) -> Bool {
        if case .graphs(let n) = self { return shows(live) && live.bool(n.big) }
        return inside.contains { $0.isBig(live) }
    }
    /// What makes way for a large graph: all that `yields` in the same column. One above the other, the screen is one column.
    @MainActor static func gone(_ nodes: [ScreenNode], _ live: LiveState, wide: Bool) -> Set<String> {
        guard let holder = nodes.first(where: { $0.isBig(live) }) else { return [] }
        if wide, case .split(let n) = holder { return gone(n.first, live, wide: wide).union(gone(n.second, live, wide: wide)) }
        return Set(nodes.flatMap { node in node.isBig(live) ? Array(gone(node.inside, live, wide: wide)) : node.showing(live).filter { $0.yields != nil }.map(\.id) })
    }

    /// The length of each banner that shows now, in steps of about half a line on a phone.
    @MainActor func banners(_ live: LiveState) -> [Int] {
        guard shows(live) else { return [] }
        if case .banner(let n) = self { return [live[n.text].count / 24] }
        return inside.flatMap { $0.banners(live) }
    }

    /// This part and all the parts in it that show now.
    @MainActor func showing(_ live: LiveState) -> [NodeBase] {
        guard shows(live) else { return [] }
        return [base] + inside.flatMap { $0.showing(live) }
    }
}

/// A value the screen wrote down, or the one live state holds now.
extension LiveState {
    subscript(_ bind: Bind<Bool>) -> Bool { switch bind { case .value(let v): v; case .state(let key): bool(key) } }
    subscript(_ bind: Bind<Double>) -> Double { switch bind { case .value(let v): v; case .state(let key): number(key) } }
    subscript(_ bind: Bind<Tone>) -> Tone { switch bind { case .value(let v): v; case .state(let key): tone(key) } }
    subscript(_ bind: Bind<IconName>) -> IconName { switch bind { case .value(let v): v; case .state(let key): icon(key) } }
    subscript(_ list: Options) -> [Option] {
        switch list {
        case .fixed(let all): all.map { o in Option(id: o.id, title: self[o.title], detail: o.detail.map { self[$0] }) }
        case .state(let key): options(key)
        }
    }

    /// How the core's language writes numbers. The person's own settings count where they are for the same language.
    var locale: Locale {
        let spoken = Locale(identifier: rules)
        return Locale.current.language.languageCode == spoken.language.languageCode ? .current : spoken
    }
    var direction: LayoutDirection { rightToLeft ? .rightToLeft : .leftToRight }
}

/// The sizes the tokens leave to each platform. Everything else comes from Generated/Tokens.swift.
enum Measure {
    static let bar: CGFloat = 640
    /// A page of rows, which a wide window doesn't make wider.
    static let page: CGFloat = 700
    /// The controls of a phone held sideways.
    static let side: CGFloat = 88
    /// What an iPad shows beside a screen.
    static let beside: CGFloat = 360
    /// The least width of one of the `tiles`.
    static let tile: CGFloat = 92
    static let ring: CGFloat = 26
    static let ringLine: CGFloat = 4
    /// The big note shrinks from its token size to this when there is little room, and further only on a phone held sideways.
    static let leastReading: CGFloat = 84
    static let leastReadingSideways: CGFloat = 56
    static let leastList: CGFloat = 96
    /// Three choices and part of the next, so it is plain that there are more.
    static let leastChoices: CGFloat = 154
}
extension DrawingHeight {
    /// Smallest and usual height. Only `fill` takes more.
    func range(touched: Bool, in window: CGSize) -> (least: CGFloat, usual: CGFloat) {
        let roomy = window.isWide && !window.isShort
        return switch self {
        case .strip: roomy ? (52, 52) : touched ? (window.isShort ? 36 : Touch.least, Touch.least) : (36, 36)
        case .short: roomy ? (120, 120) : (72, 96)
        case .tall: roomy ? (300, 320) : window.isShort ? (220, 240) : (270, 280)
        case .medium: roomy ? (220, 220) : window.isShort ? (96, 110) : (160, 180)
        case .fill: (44, 160)
        }
    }
}
