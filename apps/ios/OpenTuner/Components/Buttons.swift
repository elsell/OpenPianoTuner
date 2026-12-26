import SwiftUI

struct ButtonView: View {
    let n: ButtonNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @Environment(\.place) private var place

    var body: some View {
        styled
            .disabled(!live[n.enabled])
            .keyboardShortcut(shortcut)
            .accessibilityLabel(live[n.title])
            .accessibilityAddTraits(live[n.active] ? .isSelected : [])
    }

    @ViewBuilder private var styled: some View {
        let active = live[n.active], fill = live[n.fill]
        switch place {
        case .toolbar:
            button { label(.icon).foregroundStyle(active ? Palette.accent : Palette.text) }
        case .bar, .side:
            let shape = place == .side || !fill ? Parts.icon : .both
            // Starting is the one thing to press. Once it is going it steps back, so the reading is what stands out.
            let leads = n.role == .primary && !active
            let look = button {
                label(shape)
                    .foregroundStyle(leads ? Palette.onAccent : active ? Palette.accent : Palette.text)
                    .frame(maxWidth: fill && place == .bar ? .infinity : nil, minHeight: Touch.least - Space.m.points)
            }
                .buttonBorderShape(shape == .icon ? .circle : .capsule)
                .controlSize(.regular)
            if leads { look.buttonStyle(.glassProminent) } else { look.buttonStyle(.glass) }
        case .form where !(n.role == .primary && fill):
            button { label(.both).fontWeight(n.role == .primary ? .semibold : nil) }
        case .form, .formRow, .screen, .panel, .row:
            let chevron = !fill && (icon == .previous || icon == .next)
            let look = button {
                label(chevron ? .icon : .both)
                    .foregroundStyle(n.role == .primary ? Palette.onAccent : n.role == .destructive ? Palette.off : Palette.accent)
                    .frame(maxWidth: fill ? .infinity : nil, minHeight: Touch.least - Space.l.points)
            }
            .buttonBorderShape(.capsule)
            switch n.role {
            case .primary: look.buttonStyle(.borderedProminent)
            case .secondary, .destructive: look.buttonStyle(.bordered)
            case .quiet: look.buttonStyle(.borderless)
            }
        }
    }

    private enum Parts { case icon, both }
    private var icon: IconName? { n.icon.map { live[$0] } }

    private func button(@ViewBuilder _ label: () -> some View) -> some View {
        Button(role: n.role == .destructive ? .destructive : nil) { model.act(n.action) } label: { label() }
    }
    @ViewBuilder private func label(_ shape: Parts) -> some View {
        let title = Text(live[n.title]).lineLimit(1).minimumScaleFactor(0.7)
        if let icon {
            let picture = Image(systemName: icon.symbol).contentTransition(.symbolEffect(.replace))
            switch shape {
            case .icon: picture.frame(minWidth: place == .toolbar ? nil : Touch.least - Space.m.points)
            case .both: Label { title } icon: { picture }
            }
        } else {
            title
        }
    }
    /// For an iPad with a keyboard, wherever the screen has these: arrows for the next and last, space for the main thing.
    private var shortcut: KeyboardShortcut? {
        switch (place, icon) {
        case (.bar, .previous), (.side, .previous): KeyboardShortcut(.leftArrow, modifiers: [])
        case (.bar, .next) where !live[n.fill], (.side, .next) where !live[n.fill]: KeyboardShortcut(.rightArrow, modifiers: [])
        case (.bar, _) where n.role == .primary, (.side, _) where n.role == .primary: KeyboardShortcut(.space, modifiers: [])
        case (.toolbar, .settings): KeyboardShortcut(",")
        default: nil
        }
    }
}

struct LinkView: View {
    let n: LinkNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live

    var body: some View {
        Button { model.act(.opening(n.opens)) } label: {
            HStack(spacing: Space.s.points) {
                if let icon = n.icon {
                    Label { Text(live[n.title]).foregroundStyle(Palette.text) } icon: { Image(systemName: live[icon].symbol).foregroundStyle(Palette.accent) }
                } else {
                    Text(live[n.title]).foregroundStyle(Palette.text)
                }
                Spacer(minLength: 0)
                if let detail = n.detail { Text(live[detail]).foregroundStyle(Palette.textSecondary) }
                Image(systemName: "chevron.forward").font(TypeRole.label.font).foregroundStyle(Palette.textMuted).accessibilityHidden(true)
            }
            .contentShape(.rect)
        }
    }
}
