import SwiftUI

struct WordsView: View {
    let n: TextNode
    @Environment(LiveState.self) private var live
    @Environment(\.place) private var place

    var body: some View {
        ZStack(alignment: n.align == .center ? .top : .topLeading) {
            // A live sentence keeps two lines, so the drawings beside it hold still.
            if place == .panel, n.style == .detail { Text(verbatim: " \n ").font(role.font).hidden() }
            words
        }
        .fixedSize(horizontal: false, vertical: true)
        .frame(maxWidth: place == .row && n.base.grow == nil ? nil : .infinity, alignment: n.align == .center ? .center : .leading)
    }
    private var words: some View {
        Text(live[n.text])
            .font(role.font)
            .foregroundStyle(live[n.tone].color)
            .multilineTextAlignment(n.align == .center ? .center : .leading)
            // Beside other things a line stays a line. On its own it takes as many as it needs.
            .lineLimit(place == .row ? 1 : nil)
            .minimumScaleFactor(place == .row ? 0.7 : 1)
            .accessibilityAddTraits(n.style == .title ? .isHeader : [])
    }
    private var role: TypeRole {
        switch n.style {
        case .title: .title
        case .headline: .headline
        case .body: .body
        case .detail: .detail
        case .label: .label
        }
    }
}

extension TypeRole {
    /// Stands in a value's place while nothing has been read yet.
    @MainActor var nothing: Text { Text(verbatim: "–").font(font.weight(.light)).foregroundStyle(Palette.textMuted.opacity(0.6)) }
}

struct StatView: View {
    let n: StatNode
    @Environment(LiveState.self) private var live

    var body: some View {
        if live[n.large] { large } else { small }
    }
    private var large: some View {
        VStack(spacing: Space.xs.points) {
            Text(live[n.label]).font(TypeRole.label.font).foregroundStyle(Palette.textMuted)
            Text(live[n.value]).font(TypeRole.amount.font).foregroundStyle(Palette.text).lineLimit(1).minimumScaleFactor(0.5)
            if let detail = n.detail, !live[detail].isEmpty { Text(live[detail]).font(TypeRole.detail.font).foregroundStyle(live[n.tone].color).multilineTextAlignment(.center) }
        }
        .frame(maxWidth: .infinity)
        .alignmentGuide(.listRowSeparatorLeading) { _ in 0 } // the line under it begins where the others do, not at the words
        .accessibilityElement(children: .combine)
    }
    private var small: some View {
        let value = live[n.value]
        let shown: Text = value.isEmpty ? TypeRole.value.nothing : Text(value).font(TypeRole.value.font).foregroundStyle(live[n.tone].color)
        return VStack(alignment: .leading, spacing: 0) {
            Text(live[n.label]).font(TypeRole.label.font).foregroundStyle(Palette.textMuted)
            shown.accessibilityHidden(value.isEmpty)
            if let detail = n.detail { Text(live[detail]).font(TypeRole.detail.font).foregroundStyle(Palette.textSecondary) }
        }
        .lineLimit(1)
        .minimumScaleFactor(0.6)
        .fixedSize(horizontal: false, vertical: true)
        .frame(maxWidth: .infinity, alignment: .leading)
        .accessibilityElement(children: .combine)
    }
}

struct BadgeView: View {
    let n: BadgeNode
    @Environment(LiveState.self) private var live

    var body: some View {
        Tag(text: live[n.text], tone: live[n.tone])
            .frame(maxWidth: n.base.grow == nil ? nil : .infinity, alignment: .leading)
    }
}

/// The look of a badge, on its own or in a list row.
struct Tag: View {
    let text: String
    let tone: Tone

    var body: some View {
        Text(text)
            .font(TypeRole.label.font)
            .foregroundStyle(tone.color)
            .lineLimit(1)
            .padding(.horizontal, Space.s.points)
            .padding(.vertical, Space.xs.points)
            .background(tone.color.opacity(0.14), in: .capsule)
    }
}

struct BannerView: View {
    let n: BannerNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @Environment(\.place) private var place

    var body: some View {
        let tone = live[n.tone].color
        if place == .form {
            Label(live[n.text], systemImage: IconName.warning.symbol).font(TypeRole.detail.font).foregroundStyle(tone)
        } else {
            Stack(axis: .horizontal, gap: Space.m.points, across: .center) {
                Text(live[n.text])
                    .font(TypeRole.detail.font)
                    .foregroundStyle(Palette.text)
                    .fixedSize(horizontal: false, vertical: true)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .layoutValue(key: Grow.self, value: 1)
                if let button = n.button, let action = n.action {
                    Button { model.act(action) } label: { Text(live[button]).frame(minHeight: Touch.least - Space.m.points) }
                        .buttonStyle(.bordered)
                        .buttonBorderShape(.capsule)
                        .tint(tone)
                        .fixedSize()
                }
            }
            .padding(.horizontal, Space.m.points)
            .padding(.vertical, Space.s.points)
            .background(tone.opacity(0.12), in: .rect(cornerRadius: Radius.panel, style: .continuous))
            .accessibilityElement(children: .contain)
        }
    }
}

/// A page's own first words: a picture in a circle, what there is to say, and a line under it.
struct HeroView: View {
    let n: HeroNode
    @Environment(LiveState.self) private var live

    var body: some View {
        let tone = live[n.tone].color
        VStack(spacing: Space.xs.points) {
            Image(systemName: live[n.icon].symbol)
                .font(TypeRole.title.font)
                .foregroundStyle(tone)
                .frame(width: Measure.seal, height: Measure.seal)
                .background(tone.opacity(0.14), in: .circle)
                .padding(.bottom, Space.s.points)
                .accessibilityHidden(true)
            Text(live[n.title]).font(TypeRole.title.font).foregroundStyle(Palette.text).accessibilityAddTraits(.isHeader)
            if let text = n.text { Text(live[text]).font(TypeRole.body.font).foregroundStyle(Palette.textSecondary) }
        }
        .multilineTextAlignment(.center)
        .fixedSize(horizontal: false, vertical: true)
        .frame(maxWidth: .infinity)
        .padding(.horizontal, Space.s.points)
        .padding(.top, Space.s.points)
    }
}

struct EmptyPlaceView: View {
    let n: EmptyNode
    @Environment(LiveState.self) private var live

    var body: some View {
        ContentUnavailableView(live[n.title], systemImage: live[n.icon].symbol, description: n.text.map { Text(live[$0]) })
            .listRowBackground(Color.clear)
    }
}
