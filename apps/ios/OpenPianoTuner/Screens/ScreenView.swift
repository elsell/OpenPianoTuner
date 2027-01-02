import SwiftUI

/// One screen of the pack: its title, its toolbar, its control bar and what it holds.
struct ScreenView: View {
    let screen: Screen
    /// The way out of the area this is a tab of.
    var leave: ScreenNode?
    /// It isn't in a sheet, which is never too wide to read.
    var fillsWindow = false
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @Environment(\.window) private var window

    var body: some View {
        let _ = Probe.add("screen")
        content
            .background(Palette.background, ignoresSafeAreaEdges: .all)
            .navigationTitle(screen.titleOpens == nil ? live[screen.title] : "")
            .navigationSubtitle(screen.titleOpens == nil ? subtitle : "")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                let buttons = screen.toolbar.filter { $0.shows(live) }
                let leaves = leave?.shows(live) ?? false
                if let leave, leaves {
                    ToolbarItem(placement: .topBarLeading) { NodeView(node: leave) }
                }
                if let opens = screen.titleOpens {
                    ToolbarItem(placement: .topBarLeading) { TitleButton(title: live[screen.title], subtitle: subtitle, buttons: buttons.count + (leaves ? 1 : 0)) { model.act(.opening(opens)) } }
                        .sharedBackgroundVisibility(.hidden)
                }
                ToolbarItemGroup(placement: .topBarTrailing) {
                    ForEach(buttons) { NodeView(node: $0) }
                }
            }
            .environment(\.place, .toolbar)
    }

    private var startsWithHeading: Bool {
        switch screen.body.first {
        case .section(let first)?: first.title != nil
        case .groupedList?: false
        default: true
        }
    }
    private var subtitle: String { screen.subtitle.map { live[$0] } ?? "" }

    @ViewBuilder private var content: some View {
        if screen.top.isEmpty {
            page
        } else {
            VStack(spacing: 0) {
                top
                page
            }
        }
    }
    /// What stays in sight while the page scrolls under it.
    private var top: some View {
        VStack(spacing: Space.s.points) { Nodes(screen.top) }
            .environment(\.place, .panel)
            .padding(Space.m.points)
            .background(Palette.surface, in: .rect(cornerRadius: Radius.panel, style: .continuous))
            .padding(.horizontal, Space.l.points)
            .padding(.vertical, Space.s.points)
            .overlay(alignment: .bottom) { Palette.line.frame(height: 1) }
    }
    @ViewBuilder private var page: some View {
        switch screen.layout {
        case .form:
            Form { Nodes(screen.body) }
                .scrollContentBackground(.hidden)
                // Where no heading comes first, the form would leave a gap for one.
                .contentMargins(.top, startsWithHeading && screen.top.isEmpty ? nil : Space.s.points, for: .scrollContent)
                // A phone held sideways keeps the form's own edges, which mind its corners.
                .contentMargins(.horizontal, fillsWindow && !window.isShort && window.width > Measure.page ? (window.width - Measure.page) / 2 : nil, for: .scrollContent)
                .scrollDismissesKeyboard(.interactively)
                .environment(\.place, .form)
                .safeAreaInset(edge: .bottom, spacing: 0) { bottomBar.environment(\.barHasKeys, false) }
                .modifier(Scrolls())
        case .scroll:
            ScrollView {
                Stack(axis: .vertical, gap: Space.l.points) { Nodes(screen.body) }
                    .padding(Space.l.points)
            }
            .environment(\.place, .screen)
        case .fixed:
            Fitted(nodes: screen.body)
                .environment(\.place, .screen)
                .safeAreaInset(edge: .bottom, spacing: 0) { if !window.isShort { bottomBar } }
                .safeAreaInset(edge: .trailing, spacing: 0) { if window.isShort { sideBar } }
        }
    }

    /// The controls of a live screen, where a thumb already is: along the bottom, or down the side of a phone held sideways.
    private var bottomBar: some View {
        bar {
            Stack(axis: .horizontal, gap: Space.s.points, across: .center) { Nodes(screen.bar) }
                .frame(maxWidth: Measure.bar)
                .padding(.horizontal, Space.l.points)
                .padding(.vertical, Space.s.points)
                .environment(\.place, .bar)
        }
    }
    private var sideBar: some View {
        bar {
            VStack(spacing: Space.s.points) { Nodes(screen.bar) }
                .frame(width: Measure.side)
                .padding(.trailing, Space.s.points)
                .environment(\.place, .side)
        }
    }
    @ViewBuilder private func bar(@ViewBuilder _ buttons: () -> some View) -> some View {
        if screen.bar.contains(where: { $0.shows(live) }) {
            // No spacing, so that neighbouring buttons stay apart instead of running together.
            GlassEffectContainer(spacing: 0) { buttons() }
                .dynamicTypeSize(...DynamicTypeSize.xxxLarge)
                // In every language: its arrows go down and up the keyboard, which has its low end on the left.
                .environment(\.layoutDirection, .leftToRight)
        }
    }
}

/// What was left out of a `fixed` screen, for each room it was worked out for. Trying every way costs much more than a frame, so it
/// outlives the screen: whoever goes back and forth between screens waits for it once.
@MainActor @Observable final class Fits {
    /// The parts that leave, or nothing where all of them stay and the screen scrolls.
    typealias Aside = Set<String>?

    struct Room: Hashable {
        let size: CGSize
        let typeSize: DynamicTypeSize
        let showing: [String]
        /// How long the banners are, roughly: another line takes its room from the rest.
        let banners: [Int]
    }
    fileprivate(set) var known: [Room: Aside] = [:]

    /// Other screens or words need another room.
    func forget() { known = [:] }
}

/// The body of a `fixed` screen: as tall as the window, with the parts that `yields` names left out where there is no room for them.
private struct Fitted: View {
    let nodes: [ScreenNode]
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @Environment(\.window) private var window
    @Environment(\.dynamicTypeSize) private var typeSize
    /// What was left out last, on a screen that didn't have to scroll.
    @State private var last: Set<String> = []
    /// What this view really gets. A window says its new size before its bars have taken theirs, and a screen worked out for the
    /// moment in between would keep parts away, or scroll, for good.
    @State private var size = CGSize.zero

    private typealias Aside = Fits.Aside

    var body: some View {
        let fits = model.fits
        let gone = ScreenNode.gone(nodes, live, wide: window.isWide)
        let showing = nodes.flatMap { $0.showing(live) }.filter { !gone.contains($0.id) }
        let room = Fits.Room(size: size, typeSize: typeSize, showing: showing.map(\.id), banners: nodes.flatMap { $0.banners(live) })
<<<<<<< HEAD
        let _ = Probe.add(fits.known[room] == nil ? "fit_unknown" : "fit")
        let _ = fits.known[room] == nil ? Probe.note("no fit for \(size) \(room.showing.count) parts, \(fits.known.count) known") : ()
=======
>>>>>>> origin/main
        // While a new room is worked out the screen stays as it was, so that nothing on it starts over.
        screen(fits.known[room] ?? .some(last), gone)
            .frame(minWidth: 0, maxWidth: .infinity, minHeight: 0, maxHeight: .infinity, alignment: .top)
            .onGeometryChange(for: CGSize.self, of: { $0.size }) { size = $0 }
            .overlay(alignment: .top) {
                // A window that opens says it has no width or height at first.
                if size.width > 0, size.height > 0, fits.known[room] == nil {
                    ViewThatFits(in: .vertical) {
                        ForEach(asides(showing), id: \.self) { aside in
                            screen(aside, gone).onAppear {
                                fits.known.updateValue(aside, forKey: room)
                                if let aside { last = aside }
                            }
                        }
                    }
                    // Each room is worked out anew: a view that is there already doesn't appear again.
                    .id(room)
                    .environment(\.measuring, true).opacity(0).allowsHitTesting(false).accessibilityHidden(true)
                }
            }
    }

    @ViewBuilder private func screen(_ aside: Aside, _ gone: Set<String>) -> some View {
        if let aside {
            parts(without: aside.union(gone))
        } else {
            // Only at the largest text sizes, or in a very small window, is there anything to scroll to.
            ScrollView { parts(without: gone) }.scrollBounceBehavior(.basedOnSize)
        }
    }

    private func parts(without aside: Set<String>) -> some View {
        Squeezed {
            Stack(axis: .vertical, gap: Space.s.points) { Nodes(nodes) }
                .padding(.horizontal, Space.l.points)
                // The bars of a phone held sideways have air of their own.
                .padding(.top, window.isShort ? 0 : Space.s.points)
                .padding(.bottom, window.isShort ? Space.xs.points : Space.s.points)
        }
        .environment(\.aside, aside)
    }

    /// What could be left out, the smallest loss first, and scrolling last. This counts in twos, with the part that yields most as
    /// the lowest digit: a part leaves only when all those that yield more aren't enough, and they come back if there is room.
    private func asides(_ showing: [NodeBase]) -> [Aside] {
        let parts = showing.filter { $0.yields != nil }.sorted { ($0.yields ?? 0) > ($1.yields ?? 0) }.map(\.id)
        let leaving: [Aside] = (0..<(1 << parts.count)).map { count in Set(parts.indices.filter { (count >> $0) & 1 == 1 }.map { parts[$0] }) }
        return leaving + [nil]
    }
}

/// The screen's name, which opens what it is about.
private struct TitleButton: View {
    let title: String
    let subtitle: String
    /// How many buttons stand beside it.
    let buttons: Int
    let open: () -> Void
    @Environment(\.window) private var window
    /// Never so wide that the last button goes into a menu for want of room.
    private var widest: CGFloat {
        let left = window.width - CGFloat(buttons) * (Touch.least + Space.m.points) - 3 * Space.l.points - Space.xs.points
        return max(0, min(left, window.width * (window.isWide ? 0.25 : 0.36)))
    }

    var body: some View {
        Button(action: open) {
            AtMost(width: widest) { words }
                .frame(minHeight: Touch.least)
                .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(Text("\(title), \(subtitle)"))
        .accessibilityAddTraits(.isHeader)
    }
    private var words: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: Space.xs.points) {
                Text(title).font(TypeRole.headline.font).foregroundStyle(Palette.text)
                Image(systemName: IconName.down.symbol).font(TypeRole.label.font).foregroundStyle(Palette.textMuted)
            }
            if !subtitle.isEmpty { Text(subtitle).font(TypeRole.label.font).foregroundStyle(Palette.textSecondary) }
        }
        .lineLimit(1)
        .minimumScaleFactor(0.85)
        .dynamicTypeSize(...DynamicTypeSize.xxLarge)
    }
}

/// As wide as its content likes, up to a limit. A toolbar would otherwise squeeze a title that can be shortened down to nothing.
private struct AtMost: Layout {
    let width: CGFloat

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout Void) -> CGSize {
        guard let view = subviews.first else { return .zero }
        let wide = min(width, view.sizeThatFits(.unspecified).width.rounded(.up))
        return CGSize(width: wide, height: view.sizeThatFits(.init(width: wide, height: nil)).height)
    }
    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout Void) {
        subviews.first?.place(at: bounds.origin, proposal: .init(bounds.size))
    }
}

/// Asked how tall it would like to be, it answers with the least it can be, because that is what decides whether it fits.
private struct Squeezed: Layout {
    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout Void) -> CGSize {
        subviews.first?.sizeThatFits(.init(width: proposal.width, height: proposal.height ?? 0)) ?? .zero
    }
    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout Void) {
        subviews.first?.place(at: bounds.origin, proposal: .init(bounds.size))
    }
}

extension ActionCall {
    static func opening(_ screen: ScreenId) -> ActionCall { ActionCall(.appOpen, ["screen": .text(screen.rawValue)]) }
}
extension CGSize {
    /// A phone held sideways.
    var isShort: Bool { width > height && height < 500 }
    var isWide: Bool { width >= 700 || isShort }
}

/// Lets a control scroll the form it is in.
private struct Scrolls: ViewModifier {
    func body(content: Content) -> some View { ScrollViewReader { form in content.environment(\.form, form) } }
}
