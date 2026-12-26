import SwiftUI

/// One screen of the pack: its title, its toolbar, its control bar and what it holds.
struct ScreenView: View {
    let screen: Screen
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @Environment(\.window) private var window

    var body: some View {
        content
            .background(Palette.background, ignoresSafeAreaEdges: .all)
            .navigationTitle(screen.titleOpens == nil ? live[screen.title] : "")
            .navigationSubtitle(screen.titleOpens == nil ? subtitle : "")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                if let opens = screen.titleOpens {
                    ToolbarItem(placement: .topBarLeading) { TitleButton(title: live[screen.title], subtitle: subtitle) { model.act(.opening(opens)) } }
                        .sharedBackgroundVisibility(.hidden)
                }
                ToolbarItemGroup(placement: .topBarTrailing) {
                    ForEach(screen.toolbar.filter { $0.shows(live) }) { NodeView(node: $0) }
                }
            }
            .environment(\.place, .toolbar)
    }

    private var subtitle: String { screen.subtitle.map { live[$0] } ?? "" }

    @ViewBuilder private var content: some View {
        switch screen.layout {
        case .form:
            Form { Nodes(screen.body) }
                .scrollContentBackground(.hidden)
                .scrollDismissesKeyboard(.interactively)
                .environment(\.place, .form)
        case .scroll:
            ScrollView {
                Stack(axis: .vertical, gap: Space.l.points) { Nodes(screen.body) }
                    .padding(Space.l.points)
            }
            .environment(\.place, .panel)
        case .fixed:
            GeometryReader { room in
                // It fits. Only at the largest text sizes, or in a very small window, is there anything to scroll to.
                ScrollView {
                    Fitted(room: room.size) {
                        Stack(axis: .vertical, gap: Space.s.points) { Nodes(screen.body) }
                            .padding(.horizontal, Space.l.points)
                            .padding(.vertical, Space.s.points)
                    }
                }
                .scrollBounceBehavior(.basedOnSize)
            }
            .environment(\.place, .screen)
            .safeAreaInset(edge: .bottom, spacing: 0) { if !window.isShort { bar } }
            .safeAreaInset(edge: .trailing, spacing: 0) { if window.isShort { bar } }
        }
    }

    /// The controls of a live screen, where a thumb already is: along the bottom, or down the side of a phone held sideways.
    @ViewBuilder private var bar: some View {
        if !screen.bar.isEmpty {
            // No spacing, so that neighbouring buttons stay apart instead of running together.
            GlassEffectContainer(spacing: 0) {
                if window.isShort {
                    VStack(spacing: Space.s.points) { Nodes(screen.bar) }
                        .padding(.trailing, Space.s.points)
                        .environment(\.place, .side)
                } else {
                    Stack(axis: .horizontal, gap: Space.s.points, across: .center) { Nodes(screen.bar) }
                        .frame(maxWidth: Measure.bar)
                        .padding(.horizontal, Space.l.points)
                        .padding(.vertical, Space.s.points)
                        .environment(\.place, .bar)
                }
            }
            .dynamicTypeSize(...DynamicTypeSize.accessibility1)
        }
    }
}

/// The screen's name, which opens what it is about.
private struct TitleButton: View {
    let title: String
    let subtitle: String
    let open: () -> Void
    @Environment(\.window) private var window

    var body: some View {
        Button(action: open) {
            AtMost(width: window.width * (window.isWide ? 0.25 : 0.36)) { words }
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
                Image(systemName: "chevron.down").font(TypeRole.label.font).foregroundStyle(Palette.textMuted)
            }
            if !subtitle.isEmpty { Text(subtitle).font(TypeRole.label.font).foregroundStyle(Palette.textSecondary) }
        }
        .lineLimit(1)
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

/// Gives its content the whole room, or more if it can't be made to fit.
private struct Fitted: Layout {
    let room: CGSize

    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout Void) -> CGSize {
        let needed = subviews.first?.sizeThatFits(.init(room)).height ?? 0
        return CGSize(width: room.width, height: max(room.height, needed))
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
