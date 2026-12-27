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
            VStack(alignment: .leading, spacing: 0) {
                Text(row.title).font(TypeRole.body.font).foregroundStyle(row.trailing.isEmpty ? row.tone.color : Palette.text)
                if !row.detail.isEmpty { Text(row.detail).font(TypeRole.detail.font).foregroundStyle(Palette.textSecondary) }
            }
            if !typeSize.isAccessibilitySize { Spacer(minLength: 0) }
            if !row.badge.isEmpty { Tag(text: row.badge, tone: .accent) }
            if !row.trailing.isEmpty { Text(row.trailing).font(TypeRole.detail.font).monospacedDigit().foregroundStyle(row.tone == .plain ? Palette.textSecondary : row.tone.color).lineLimit(1) }
            if picks, row.selected, row.badge.isEmpty { Image(systemName: IconName.checkMark.symbol).font(TypeRole.headline.font).foregroundStyle(Palette.accent) }
        }
        .frame(maxWidth: .infinity, minHeight: Touch.least, alignment: .leading)
        .contentShape(.rect)
        .accessibilityElement(children: .combine)
    }
}

/// Rows in groups that open and close, each a section of the form with its heading as the first row.
struct GroupedListView: View {
    let n: GroupedListNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live

    private struct Group: Identifiable {
        let head: Row
        var rows: [Row] = []
        var id: String { head.id }
    }
    private var groups: [Group] {
        live.rows(n.items).reduce(into: []) { all, row in
            if row.heading { all.append(Group(head: row)) } else if !all.isEmpty { all[all.count - 1].rows.append(row) }
        }
    }

    var body: some View {
        let groups = groups
        if groups.isEmpty {
            if let empty = n.empty {
                Section { Text(live[empty]).font(TypeRole.detail.font).foregroundStyle(Palette.textSecondary) }
                    .listRowBackground(Palette.surface)
            }
        } else {
            ForEach(groups) { group in
                Section {
                    heading(group.head)
                    ForEach(group.rows) { NoteRow(row: $0) }
                }
                .listRowBackground(Palette.surface)
                .listRowSeparatorTint(Palette.line)
            }
            .listSectionSpacing(Space.m.points)
        }
    }

    private func heading(_ row: Row) -> some View {
        Button { model.act(n.action.with("id", .text(row.id))) } label: {
            HStack(spacing: Space.s.points) {
                VStack(alignment: .leading, spacing: Space.xs.points) {
                    HStack(spacing: Space.s.points) {
                        Text(row.title).font(TypeRole.headline.font).foregroundStyle(Palette.text)
                        if !row.badge.isEmpty { Tag(text: row.badge, tone: .accent) }
                    }
                    // While it is closed, it only hints at what is in it.
                    Text(row.detail).font(TypeRole.detail.font).foregroundStyle(Palette.textSecondary).lineLimit(row.selected ? nil : 3)
                }
                Spacer(minLength: 0)
                Image(systemName: IconName.down.symbol).font(TypeRole.label.font).foregroundStyle(Palette.textMuted)
                    .rotationEffect(.degrees(row.selected ? 180 : 0))
            }
            .frame(maxWidth: .infinity, minHeight: Touch.least, alignment: .leading)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits([.isHeader, .isButton])
        .accessibilityValue(live.words(row.selected ? .open : .folded))
    }
}

private struct NoteRow: View {
    let row: Row

    var body: some View {
        VStack(alignment: .leading, spacing: Space.xs.points) {
            if !row.badge.isEmpty { Text(row.badge).font(TypeRole.label.font).foregroundStyle(Palette.accent) }
            Text(row.title).font(TypeRole.body.font).foregroundStyle(Palette.text)
            if !row.detail.isEmpty { Text(row.detail).font(TypeRole.detail.font).foregroundStyle(Palette.textSecondary) }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .accessibilityElement(children: .combine)
    }
}
