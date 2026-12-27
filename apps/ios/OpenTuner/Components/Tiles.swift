import SwiftUI

/// Two side by side on a phone, up to four elsewhere. Those of a line share it and are as tall as each other.
struct TilesView: View {
    let n: TilesNode
    @Environment(LiveState.self) private var live
    @Environment(\.window) private var window
    @Environment(\.dynamicTypeSize) private var typeSize

    var body: some View {
        let shown = n.children.filter { $0.shows(live) }
        let side = typeSize.isAccessibilitySize ? 1 : !window.isWide ? 2 : shown.count == 4 ? 4 : 3
        VStack(spacing: Space.m.points) {
            ForEach(Array(stride(from: 0, to: shown.count, by: side)), id: \.self) { first in
                HStack(alignment: .top, spacing: Space.m.points) {
                    ForEach(shown[first..<min(first + side, shown.count)]) { NodeView(node: $0) }
                }
                .fixedSize(horizontal: false, vertical: true)
            }
        }
    }
}

struct TileView: View {
    let n: TileNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live

    var body: some View {
        let leads = live[n.leads]
        Button { model.act(n.action) } label: {
            VStack(alignment: .leading, spacing: 2) {
                Image(systemName: live[n.icon].symbol)
                    .font(TypeRole.title.font)
                    .foregroundStyle(leads ? Palette.onAccent : Palette.accent)
                    .padding(.bottom, Space.s.points)
                    .accessibilityHidden(true)
                Text(live[n.title]).font(TypeRole.headline.font).foregroundStyle(leads ? Palette.onAccent : Palette.text)
                if let detail = n.detail { Text(live[detail]).font(TypeRole.detail.font).foregroundStyle(leads ? Palette.onAccent : Palette.textSecondary) }
            }
            .multilineTextAlignment(.leading)
            .padding(Space.l.points)
            .frame(maxWidth: .infinity, minHeight: 2 * Touch.least, maxHeight: .infinity, alignment: .topLeading)
            .background(leads ? Palette.accent : Palette.surface, in: .rect(cornerRadius: Radius.panel, style: .continuous))
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
    }
}
