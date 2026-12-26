import SwiftUI

struct RowView: View {
    let n: RowNode
    @Environment(LiveState.self) private var live
    @Environment(\.place) private var place
    @Environment(\.dynamicTypeSize) private var typeSize

    var body: some View {
        // At the largest text sizes words need the whole width, so what doesn't fit goes on to the next line.
        let layout = live[n.wrap] || (typeSize.isAccessibilitySize && n.base.grow == nil)
            ? AnyLayout(Wrap(gap: n.gap.points))
            : AnyLayout(Stack(axis: .horizontal, gap: n.gap.points, across: across))
        layout { Nodes(n.children) }
            .environment(\.place, place == .form ? .formRow : .row)
    }
    private var across: Stack.Across {
        switch n.align {
        case .center: .center
        case .top: .start
        case .baseline: .baseline
        }
    }
}

struct SplitView: View {
    let n: SplitNode
    @Environment(LiveState.self) private var live
    @Environment(\.window) private var window

    var body: some View {
        let share = live[n.share]
        Stack(axis: window.isWide ? .horizontal : .vertical, gap: gap) {
            part(n.first, share)
            part(n.second, 1 - share)
        }
    }
    private var gap: CGFloat { window.isWide && !window.isShort ? Space.l.points : Space.s.points }

    /// One above the other, a part that has nothing to stretch takes the height it needs and leaves the rest.
    private func part(_ nodes: [ScreenNode], _ share: Double) -> some View {
        let stretches = nodes.contains { $0.shows(live) && ($0.base.grow ?? 0) > 0 }
        return Stack(axis: .vertical, gap: gap) { Nodes(nodes) }
            .layoutValue(key: Grow.self, value: window.isWide || stretches ? share : 0)
    }
}

struct PanelView: View {
    let n: PanelNode
    @Environment(LiveState.self) private var live
    @Environment(\.window) private var window

    var body: some View {
        let padded = live[n.padded], roomy = window.isWide && !window.isShort
        Stack(axis: .vertical, gap: roomy ? Space.m.points : Space.s.points) {
            if let title = n.title {
                HStack(alignment: .firstTextBaseline, spacing: Space.s.points) {
                    Text(live[title]).font(TypeRole.headline.font).foregroundStyle(Palette.text)
                        .accessibilityAddTraits(.isHeader)
                    Spacer(minLength: 0)
                    if let detail = n.detail {
                        Text(live[detail]).font(TypeRole.detail.font).monospacedDigit().foregroundStyle(Palette.textSecondary)
                            .multilineTextAlignment(.trailing)
                    }
                }
                .minimumScaleFactor(0.8)
                .fixedSize(horizontal: false, vertical: true)
            }
            Nodes(n.children)
        }
        .padding(.horizontal, padded ? (roomy ? Space.l.points : Space.m.points) : 0)
        .padding(.vertical, padded ? (roomy ? Space.l.points : Space.s.points) : 0)
        .frame(maxHeight: n.base.grow == nil ? nil : .infinity, alignment: .top)
        // Without padding there is no surface either: what it holds sits straight on the screen.
        .background(padded ? Palette.surface : .clear, in: .rect(cornerRadius: Radius.panel, style: .continuous))
        .environment(\.place, .panel)
    }
}

struct SectionView: View {
    let n: SectionNode
    @Environment(LiveState.self) private var live
    @Environment(\.place) private var place

    var body: some View {
        if place == .form {
            Section {
                Nodes(n.children)
            } header: {
                if let title = n.title { Text(live[title]).textCase(nil) }
            } footer: {
                if let footer = n.footer { Text(live[footer]) }
            }
            .listRowBackground(Palette.surface)
            .listRowSeparatorTint(Palette.line)
        } else {
            VStack(alignment: .leading, spacing: Space.s.points) {
                if let title = n.title { Text(live[title]).font(TypeRole.headline.font).foregroundStyle(Palette.text).accessibilityAddTraits(.isHeader) }
                Nodes(n.children)
                if let footer = n.footer { Text(live[footer]).font(TypeRole.detail.font).foregroundStyle(Palette.textSecondary) }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(Space.l.points)
            .background(Palette.surface, in: .rect(cornerRadius: Radius.panel, style: .continuous))
            .environment(\.place, .panel)
        }
    }
}
