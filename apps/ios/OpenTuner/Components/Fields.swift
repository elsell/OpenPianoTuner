import SwiftUI

struct ChoiceView: View {
    let n: ChoiceNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @Environment(\.place) private var place
    @Environment(\.window) private var window

    var body: some View {
        let title = n.title.map { live[$0] }
        switch n.style {
        case .segmented:
            if let title {
                LabeledContent(title) { picker(title).pickerStyle(.segmented).fixedSize() }
            } else {
                picker("").pickerStyle(.segmented).labelsHidden().fixedSize(horizontal: place == .row, vertical: true)
            }
        case .menu:
            if let title, place == .form {
                picker(title).pickerStyle(.menu).tint(Palette.textSecondary)
            } else {
                picker(title ?? "").pickerStyle(.menu).labelsHidden().fixedSize()
            }
        case .list:
            if place == .form {
                rows
            } else if window.isShort, let chosen = live[n.options].first(where: { $0.id == live.text(n.value) }) {
                // On a phone held sideways there is no room for a list, so it folds into a menu.
                Menu { picker(title ?? "").pickerStyle(.inline) } label: { row(chosen, mark: "chevron.up.chevron.down") }
                    .buttonStyle(.plain)
            } else {
                ScrollViewReader { list in
                    ScrollView { rows }
                        .scrollBounceBehavior(.basedOnSize)
                        .scrollIndicatorsFlash(onAppear: true)
                        .frame(minHeight: Measure.leastChoices)
                        .onAppear { list.scrollTo(live.text(n.value)) }
                }
            }
        }
    }

    private var rows: some View {
        Rows(items: live[n.options]) { option in
            Button { choose(option.id) } label: { row(option, mark: option.id == live.text(n.value) ? IconName.checkMark.symbol : nil) }
                .buttonStyle(.plain)
                .accessibilityAddTraits(option.id == live.text(n.value) ? .isSelected : [])
        }
    }

    private func picker(_ title: String) -> some View {
        Picker(title, selection: Binding { live.text(n.value) } set: { choose($0) }) {
            ForEach(live[n.options]) { Text($0.title).tag($0.id) }
        }
    }
    private func row(_ option: Option, mark: String?) -> some View {
        HStack(spacing: Space.m.points) {
            VStack(alignment: .leading, spacing: 0) {
                Text(option.title).font(TypeRole.body.font).foregroundStyle(Palette.text)
                if let detail = option.detail, !detail.isEmpty { Text(detail).font(TypeRole.detail.font).foregroundStyle(Palette.textSecondary) }
            }
            Spacer(minLength: 0)
            if let mark {
                Image(systemName: mark).font(TypeRole.headline.font).foregroundStyle(Palette.accent).accessibilityHidden(true)
            }
        }
        .frame(minHeight: Touch.least)
        .contentShape(.rect)
    }
    private func choose(_ id: String) { model.act(n.action.with("value", .text(id))) }
}

struct ToggleView: View {
    let n: ToggleNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live

    var body: some View {
        Toggle(isOn: Binding { live.bool(n.value) } set: { model.act(n.action.with("value", .bool($0))) }) {
            Text(live[n.title]).foregroundStyle(Palette.text)
            if let detail = n.detail { Text(live[detail]).foregroundStyle(Palette.textSecondary) }
        }
        .tint(Palette.accent)
    }
}

struct SliderView: View {
    let n: SliderNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    /// Where the finger is, until the core has caught up.
    @State private var held: Double?

    var body: some View {
        VStack(alignment: .leading, spacing: Space.xs.points) {
            HStack {
                Text(live[n.title]).foregroundStyle(Palette.text)
                Spacer(minLength: Space.s.points)
                Text(live[n.shown]).monospacedDigit().foregroundStyle(Palette.textSecondary)
            }
            .accessibilityHidden(true)
            Slider(value: Binding { held ?? live.number(n.value) } set: { move($0) }, in: live[n.min]...max(live[n.min], live[n.max])) {
                Text(live[n.title])
            } onEditingChanged: { if !$0 { held = nil } }
            .accessibilityValue(live[n.shown])
        }
    }
    /// The steps are taken here, because a system slider given many small ones draws a mark for each.
    private func move(_ place: Double) {
        let value = (place / live[n.step]).rounded() * live[n.step]
        guard value != held else { return }
        held = value
        model.act(n.action.with("value", .number(value)))
    }
}

struct NumberFieldView: View {
    let n: NumberFieldNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @State private var draft = ""
    @FocusState private var typing: Bool

    var body: some View {
        LabeledContent {
            HStack(spacing: Space.xs.points) {
                TextField(live[n.title], text: $draft)
                    .keyboardType(live[n.min] < 0 ? .numbersAndPunctuation : .decimalPad)
                    .multilineTextAlignment(.trailing)
                    .monospacedDigit()
                    .foregroundStyle(Palette.accent)
                    .focused($typing)
                    .onSubmit { typing = false }
                if let unit = n.unit { Text(live[unit]).foregroundStyle(Palette.textSecondary) }
            }
        } label: {
            Text(live[n.title]).foregroundStyle(Palette.text)
        }
        .contentShape(.rect)
        .onTapGesture { typing = true }
        .toolbar {
            if typing {
                ToolbarItemGroup(placement: .keyboard) {
                    Spacer()
                    Button(live.words(.done)) { typing = false }
                }
            }
        }
        .onChange(of: live.number(n.value), initial: true) { if !typing { show() } }
        .onChange(of: typing) { if !typing { keep() } }
        .onDisappear { if typing { keep() } }
    }
    private func show() { draft = live.number(n.value).formatted(.number.locale(live.locale).grouping(.never).precision(.fractionLength(0...3))) }
    private func keep() {
        if let typed = Self.number(draft) {
            let value = min(live[n.max], max(live[n.min], (typed / live[n.step]).rounded() * live[n.step]))
            if value != live.number(n.value) { model.act(n.action.with("value", .number(value))) }
        }
        show()
    }
    /// The number that was typed. The keyboard has the point or comma of the device's region, which needn't be this language's.
    private static func number(_ typed: String) -> Double? {
        Double(String(typed.compactMap { c -> Character? in
            switch c {
            case ",", ".", "\u{066B}": "."
            case "-", "\u{2212}": "-"
            default: c.wholeNumberValue.flatMap { "\($0)".first }
            }
        }))
    }
}

struct TextFieldView: View {
    let n: TextFieldNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @State private var draft = ""
    @FocusState private var typing: Bool

    var body: some View {
        LabeledContent {
            TextField(live[n.title], text: $draft, prompt: n.placeholder.map { Text(live[$0]) })
                .multilineTextAlignment(.trailing)
                .foregroundStyle(Palette.accent)
                .focused($typing)
                .submitLabel(.done)
        } label: {
            Text(live[n.title]).foregroundStyle(Palette.text)
        }
        .contentShape(.rect)
        .onTapGesture { typing = true }
        .onChange(of: live.text(n.value), initial: true) { if !typing || live.text(n.value).isEmpty { draft = live.text(n.value) } }
        .onChange(of: draft) { if typing, draft != live.text(n.value) { model.act(n.action.with("value", .text(draft))) } }
    }
}
