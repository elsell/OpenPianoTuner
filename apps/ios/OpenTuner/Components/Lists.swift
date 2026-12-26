import SwiftUI

/// Rows one under another: the form's own rows in a form, and plain ones with a line between them anywhere else.
struct Rows<Item: Identifiable, Content: View>: View {
    let items: [Item]
    @ViewBuilder let content: (Item) -> Content
    @Environment(\.place) private var place

    var body: some View {
        if place == .form {
            ForEach(items) { content($0) }
        } else {
            LazyVStack(spacing: 0) {
                ForEach(items) { item in
                    if item.id != items.first?.id { Divider().overlay(Palette.line) }
                    content(item)
                }
            }
        }
    }
}

struct ListView: View {
    let n: ListNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live

    var body: some View {
        let rows = live.rows(n.items)
        if rows.isEmpty {
            if let empty = n.empty {
                Text(live[empty])
                    .font(TypeRole.detail.font)
                    .foregroundStyle(Palette.textMuted)
                    .frame(maxWidth: .infinity, minHeight: Touch.least, maxHeight: grows ? .infinity : nil, alignment: .leading)
            }
        } else if grows {
            ScrollView { all(rows) }
                .scrollBounceBehavior(.basedOnSize)
                .frame(minHeight: Measure.leastList, maxHeight: .infinity)
        } else {
            all(rows)
        }
    }
    private var grows: Bool { (n.base.grow ?? 0) > 0 }

    private func all(_ rows: [Row]) -> some View {
        Rows(items: rows) { row in
            if let action = n.action {
                Button { model.act(action.with("id", .text(row.id))) } label: { RowLabel(row: row, picks: true) }
                    .buttonStyle(.plain)
                    .accessibilityAddTraits(row.selected ? .isSelected : [])
            } else {
                RowLabel(row: row, picks: false)
            }
        }
    }
}

private struct RowLabel: View {
    let row: Row
    /// Tapping it does something, so the chosen one is marked.
    let picks: Bool
    @Environment(\.dynamicTypeSize) private var typeSize

    var body: some View {
        let layout = typeSize.isAccessibilitySize ? AnyLayout(VStackLayout(alignment: .leading, spacing: Space.xs.points)) : AnyLayout(HStackLayout(spacing: Space.s.points))
        layout {
            HStack(spacing: Space.s.points) {
                if row.tone != .plain { Circle().fill(row.tone.color).frame(width: Space.s.points, height: Space.s.points) }
                VStack(alignment: .leading, spacing: 0) {
                    Text(row.title).font(TypeRole.body.font).foregroundStyle(Palette.text)
                    if !row.detail.isEmpty { Text(row.detail).font(TypeRole.detail.font).foregroundStyle(Palette.textSecondary) }
                }
            }
            if !typeSize.isAccessibilitySize { Spacer(minLength: 0) }
            if !row.badge.isEmpty { Tag(text: row.badge, tone: .accent) }
            if !row.trailing.isEmpty { Text(row.trailing).font(TypeRole.detail.font).monospacedDigit().foregroundStyle(Palette.textSecondary).lineLimit(1) }
            if picks, row.selected, row.badge.isEmpty { Image(systemName: IconName.checkMark.symbol).font(TypeRole.headline.font).foregroundStyle(Palette.accent) }
        }
        .frame(maxWidth: .infinity, minHeight: Touch.least, alignment: .leading)
        .contentShape(.rect)
        .accessibilityElement(children: .combine)
    }
}
