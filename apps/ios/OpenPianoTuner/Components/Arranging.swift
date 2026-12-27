import SwiftUI

struct RowView: View {
    let n: RowNode
    @Environment(LiveState.self) private var live
    @Environment(\.place) private var place
    @Environment(\.dynamicTypeSize) private var typeSize

    var body: some View {
        // At the largest text sizes words need the whole width, so what doesn't fit goes on to the next line.
        let layout = live[n.wrap] || (typeSize.isAccessibilitySize && n.base.grow == nil && n.children.count(where: { !isIcon($0) }) > 1)
            ? AnyLayout(Wrap(gap: n.gap.points))
            : AnyLayout(Stack(axis: .horizontal, gap: n.gap.points, across: across))
        layout { Nodes(n.children) }
            .environment(\.place, place == .form ? .formRow : .row)
    }
    private func isIcon(_ node: ScreenNode) -> Bool {
        if case .button(let button) = node { live[button.iconOnly] } else { false }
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
        if window.isWide {
            let gap = window.isShort ? Space.s.points : Space.l.points, share = live[n.share]
            Stack(axis: .horizontal, gap: gap) {
                Stack(axis: .vertical, gap: gap) { Nodes(n.first) }.layoutValue(key: Grow.self, value: share)
                Stack(axis: .vertical, gap: gap) { Nodes(n.second) }.layoutValue(key: Grow.self, value: 1 - share)
            }
        } else {
            // One above the other, both parts are one column, so what grows shares the spare height across them.
            Stack(axis: .vertical, gap: Space.s.points) {
                Nodes(n.first)
                Nodes(n.second)
            }
        }
    }
}

struct PanelView: View {
    let n: PanelNode
    @Environment(LiveState.self) private var live
    @Environment(\.window) private var window

    var body: some View {
        let roomy = window.isWide && !window.isShort
        Stack(axis: .vertical, gap: roomy ? Space.m.points : window.isShort ? Space.xs.points : Space.s.points) {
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
                .lineLimit(window.isShort ? 1 : nil)
                .minimumScaleFactor(0.8)
                .fixedSize(horizontal: false, vertical: true)
            }
            Nodes(n.children)
        }
        .padding(.horizontal, roomy ? Space.l.points : Space.m.points)
        .padding(.vertical, roomy ? Space.l.points : Space.s.points)
        .frame(maxHeight: n.base.grow == nil ? nil : .infinity, alignment: .top)
        .background(Palette.surface, in: .rect(cornerRadius: Radius.panel, style: .continuous))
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
