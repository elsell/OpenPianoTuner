import SwiftUI
import UIKit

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
    @Environment(\.form) private var form
    @State private var draft = ""
    @FocusState private var typing: Bool

    var body: some View {
        field
        // In a form each one is a row of its own, right under the field.
        if typing { ForEach(rows) { suggestion($0) } }
    }
    private var rows: [Row] { n.rows.map { live.rows($0) } ?? [] }
    private func suggestion(_ row: Row) -> some View {
        Button {
            typing = false
            if let pick = n.pick { model.act(pick.with("id", .text(row.id))) }
        } label: {
            VStack(alignment: .leading, spacing: 0) {
                Text(row.title).font(TypeRole.body.font).foregroundStyle(row.tone.color)
                if !row.detail.isEmpty { Text(row.detail).font(TypeRole.detail.font).foregroundStyle(Palette.textSecondary) }
            }
            .frame(maxWidth: .infinity, minHeight: Touch.least, alignment: .leading)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .id(place(row))
    }
    private func place(_ row: Row) -> String { "\(n.base.id) \(row.id)" }

    private var field: some View {
        Group {
            if live[n.long] {
                VStack(alignment: .leading, spacing: Space.xs.points) {
                    Text(live[n.title]).font(TypeRole.detail.font).foregroundStyle(Palette.textSecondary)
                    TextField(live[n.title], text: $draft, prompt: prompt, axis: .vertical)
                        .lineLimit(2...12)
                        .focused($typing)
                }
                // Return begins a new line here, so there is a button to be done with it.
                .toolbar {
                    if typing {
                        ToolbarItemGroup(placement: .keyboard) {
                            Spacer()
                            Button(live.words(.done)) { typing = false }
                        }
                    }
                }
            } else {
                LabeledContent {
                    TextField(live[n.title], text: $draft, prompt: prompt)
                        .multilineTextAlignment(.trailing)
                        .focused($typing)
                        .submitLabel(n.kind == .search ? .search : .done)
                } label: {
                    Text(live[n.title]).foregroundStyle(Palette.text)
                }
            }
        }
        .foregroundStyle(Palette.accent)
        .keyboardType(keyboard)
        .textInputAutocapitalization(capitals)
        .autocorrectionDisabled(n.kind != .plain && n.kind != .address)
        .contentShape(.rect)
        .onTapGesture { typing = true }
        .onChange(of: live.text(n.value), initial: true) { if !typing || live.text(n.value).isEmpty { draft = live.text(n.value) } }
        // The keyboard would cover what comes in under the field. When it is only on its way, the form makes room for the field first.
        .task(id: typing ? rows.count : 0) {
            guard typing, !rows.isEmpty, (try? await Task.sleep(for: .milliseconds(400))) != nil, let last = rows.last else { return }
            withAnimation { form?.scrollTo(place(last), anchor: .bottom) }
        }
        .onChange(of: draft) { if typing, draft != live.text(n.value) { model.act(n.action.with("value", .text(draft))) } }
    }
    private var prompt: Text? { n.placeholder.map { Text(live[$0]) } }
    private var keyboard: UIKeyboardType {
        switch n.kind {
        case .phone: .phonePad
        case .email: .emailAddress
        case .code: .numbersAndPunctuation
        case .plain, .name, .address, .search: .default
        }
    }
    private var capitals: TextInputAutocapitalization {
        switch n.kind {
        case .plain: .sentences
        case .name, .address: .words
        case .code: .characters
        case .phone, .email, .search: .never
        }
    }
}

struct DateFieldView: View {
    let n: DateFieldNode
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live

    var body: some View {
        let day = Self.day(live.text(n.value))
        LabeledContent {
            HStack(spacing: Space.s.points) {
                if let day {
                    DatePicker(live[n.title], selection: Binding { day } set: { pick($0) }, displayedComponents: .date).labelsHidden()
                    Button { model.act(n.action.with("value", .text(""))) } label: {
                        Image(systemName: "xmark.circle.fill").foregroundStyle(Palette.textMuted)
                            .frame(minHeight: Touch.least).contentShape(.rect)
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel(live.words(.clear))
                } else {
                    // The calendar opens from today, and only once it is asked for.
                    Button(live[n.empty]) { pick(.now) }.buttonStyle(.borderless)
                }
            }
        } label: {
            Text(live[n.title]).foregroundStyle(Palette.text)
        }
    }
    private func pick(_ day: Date) { model.act(n.action.with("value", .text(Self.written(day)))) }

    /// How the core writes a day, whatever calendar the person uses.
    private static func written(_ day: Date) -> String {
        let c = calendar.dateComponents([.year, .month, .day], from: day)
        return String(format: "%04d-%02d-%02d", c.year ?? 0, c.month ?? 0, c.day ?? 0)
    }
    private static func day(_ text: String) -> Date? {
        let parts = text.split(separator: "-").compactMap { Int($0) }
        guard parts.count == 3 else { return nil }
        return calendar.date(from: DateComponents(year: parts[0], month: parts[1], day: parts[2], hour: 12))
    }
    private static var calendar: Calendar {
        var c = Calendar(identifier: .gregorian)
        c.timeZone = .current
        return c
    }
}
