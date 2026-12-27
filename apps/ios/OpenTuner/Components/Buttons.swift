import SwiftUI

struct ButtonView: View {
    let n: ButtonNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @Environment(\.place) private var place
    @Environment(\.dynamicTypeSize) private var typeSize
    @Environment(\.barHasKeys) private var barHasKeys

    var body: some View {
        styled
            .disabled(!live[n.enabled])
            .keyboardShortcut(shortcut)
            .accessibilityLabel(live[n.title])
            .accessibilityValue(live[n.dot] ? live.words(.waiting) : "")
            .accessibilityAddTraits(live[n.active] ? .isSelected : [])
            .sensoryFeedback(.selection, trigger: live[n.active])
    }

    @ViewBuilder private var styled: some View {
        switch place {
        case .toolbar:
            // the bar gives a symbol its own colour, but not one that carries a dot
            button { label.foregroundStyle(live[n.dot] ? Palette.accent : ink) }
        case .bar, .side:
            let shape: ButtonBorderShape = place == .side ? .roundedRectangle(radius: Radius.panel) : iconOnly ? .circle : .capsule
            let look = button { filled }.buttonBorderShape(shape)
            if leads { look.buttonStyle(.glassProminent) } else { look.buttonStyle(.glass) }
        case .form where !(n.role == .primary && live[n.fill]):
            // said in so many words, because a form gives the words beside a symbol the colour of plain text, also when it can't be pressed
            button { label.fontWeight(n.role == .primary ? .semibold : nil).foregroundStyle(leads && live[n.enabled] ? Palette.accent : ink) }
        case .form, .formRow, .screen, .panel, .row:
            let look = button { filled }.buttonBorderShape(.capsule)
            if leads {
                look.buttonStyle(.borderedProminent)
            } else if n.role == .quiet {
                look.buttonStyle(.borderless)
            } else {
                look.buttonStyle(.bordered)
            }
        }
    }

    private var icon: IconName? { n.icon.map { live[$0] } }
    private var iconOnly: Bool { icon != nil && (place == .toolbar || live[n.iconOnly]) }
    /// Starting is the one thing to press. Once it is going it steps back, so the reading is what stands out.
    private var leads: Bool { n.role == .primary && !live[n.active] }
    private var ink: Color {
        if !live[n.enabled] { return Palette.textMuted }
        if place == .toolbar || place == .bar || place == .side {
            return live[n.active] ? Palette.accent : leads ? Palette.onAccent : Palette.text
        }
        return leads ? Palette.onAccent : n.role == .destructive ? Palette.off : Palette.accent
    }

    private func button(@ViewBuilder _ label: () -> some View) -> some View {
        Button(role: n.role == .destructive ? .destructive : nil) { model.act(n.action) } label: { label() }
    }
    /// Every style but the quiet one adds a margin of its own around this.
    private var filled: some View {
        let least = n.role == .quiet ? Touch.least : Touch.least - Space.m.points
        return label
            .foregroundStyle(ink)
            .frame(minWidth: iconOnly ? least : nil, maxWidth: live[n.fill] || place == .side ? .infinity : nil, minHeight: least)
            .contentShape(.rect)
    }
    @ViewBuilder private var label: some View {
        // Long words in a row of buttons take two smaller lines before they are cut off.
        let words = live[n.title], long = words.count > 8 && (place == .bar || place == .row && n.role != .quiet && live[n.fill])
        let title = Text(words).font(long ? TypeRole.detail.font.weight(.semibold) : nil)
            .lineLimit(long ? 2 : 1).multilineTextAlignment(.center).minimumScaleFactor(0.7)
        if let icon {
            let picture = Image(systemName: icon.symbol).contentTransition(.symbolEffect(.replace))
            if live[n.dot] {
                // a toolbar keeps only the symbol of a label, and all of anything else
                ZStack(alignment: .topTrailing) { picture; Dot() }
            } else if iconOnly {
                Label { title } icon: { picture }.labelStyle(.iconOnly)
            } else if place == .side {
                VStack(spacing: 0) {
                    picture
                    title.font(TypeRole.label.font)
                }
            } else if place == .bar, typeSize >= .xxxLarge {
                title // large words need the room more than the symbol does
            } else {
                Label { title } icon: { picture }
            }
        } else {
            title
        }
    }
    /// For an iPad with a keyboard, wherever the screen has these: arrows for the next and last, space for the main thing.
    private var shortcut: KeyboardShortcut? { place == .bar && !barHasKeys ? nil : key }
    private var key: KeyboardShortcut? {
        switch (place, icon) {
        case (.bar, .previous), (.side, .previous): KeyboardShortcut(.leftArrow, modifiers: [])
        case (.bar, .next) where !live[n.fill], (.side, .next) where !live[n.fill]: KeyboardShortcut(.rightArrow, modifiers: [])
        case (.bar, _) where n.role == .primary, (.side, _) where n.role == .primary: KeyboardShortcut(.space, modifiers: [])
        case (.toolbar, .settings): KeyboardShortcut(",")
        default: nil
        }
    }
}

/// Something waits behind a button.
private struct Dot: View {
    var body: some View {
        Circle().fill(Palette.off).frame(width: Space.s.points, height: Space.s.points).offset(x: Space.xs.points, y: -Space.xs.points)
    }
}

struct LinkView: View {
    let n: LinkNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @Environment(\.dynamicTypeSize) private var typeSize

    var body: some View {
        // very large words go under each other rather than break
        let words = typeSize.isAccessibilitySize ? AnyLayout(VStackLayout(alignment: .leading, spacing: Space.xs.points)) : AnyLayout(HStackLayout(spacing: Space.s.points))
        Button { model.act(.opening(n.opens)) } label: {
            HStack(spacing: Space.s.points) {
                words {
                    if let icon = n.icon {
                        Label { Text(live[n.title]).foregroundStyle(Palette.text) } icon: { Image(systemName: live[icon].symbol).foregroundStyle(Palette.accent) }
                    } else {
                        Text(live[n.title]).foregroundStyle(Palette.text)
                    }
                    if !typeSize.isAccessibilitySize { Spacer(minLength: 0) }
                    if let detail = n.detail { Text(live[detail]).foregroundStyle(Palette.textSecondary) }
                }
                if typeSize.isAccessibilitySize { Spacer(minLength: 0) }
                Image(systemName: "chevron.forward").font(TypeRole.label.font).foregroundStyle(Palette.textMuted).accessibilityHidden(true)
            }
            .contentShape(.rect)
        }
    }
}
