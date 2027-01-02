import SwiftUI

/// The tabs, and the sheet over them.
struct AppView: View {
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @Environment(\.horizontalSizeClass) private var sizeClass

    var body: some View {
        ZStack {
            Palette.background.ignoresSafeArea()
            if model.ready {
                GeometryReader { window in
                    tabs
                        .sheet(item: Binding { beside ? nil : model.sheet } set: { if $0 == nil { model.dismiss() } }) { screen in
                            // Halfway up a phone, so the instrument behind stays in view and in use.
                            let half = screen == model.halfSheet
                            SheetView(root: screen)
                                .presentationDetents(half ? [.medium, .large] : [.large])
                                .presentationBackgroundInteraction(half ? .enabled(upThrough: .medium) : .automatic)
                                .presentationContentInteraction(half ? .scrolls : .automatic)
                        }
                        .environment(\.window, window.size)
                }
                // On an iPad there is room for it beside the screen.
                .inspector(isPresented: Binding { beside } set: { if !$0 { model.dismiss() } }) {
                    if let screen = model.halfSheet { SheetView(root: screen).inspectorColumnWidth(Measure.beside) }
                }
            }
        }
        .tint(Palette.accent)
        .background { Phase() }
        .environment(\.locale, live.locale)
        .environment(\.layoutDirection, live.direction)
        .onChange(of: [live.settingsTheme, live.direction == .rightToLeft ? "rtl" : "ltr"], initial: true) { dress() }
    }

    private var tabs: some View {
        let area = model.area
        return TabView(selection: Binding { model.tab } set: { model.show(tab: $0) }) {
            ForEach(area.tabs) { tab in
                Tab(live[tab.title], systemImage: tab.icon.symbol, value: tab.screen) {
                    NavigationStack(path: Binding { model.tab == tab.screen ? model.pages : [] } set: { if model.tab == tab.screen { model.pages = $0 } }) {
                        ScreenView(screen: model.pack.screen(tab.screen), leave: area.leave, fillsWindow: true)
                            .navigationDestination(for: ScreenId.self) { ScreenView(screen: model.pack.screen($0), fillsWindow: true) }
                    }
                }
            }
        }
        // Another area is another set of tabs, not the same one with other names.
        .id(area.id)
        .tabViewStyle(.sidebarAdaptable)
        // The instrument gets the iPad's whole width. The sidebar is a button away.
        .defaultAdaptableTabBarPlacement(.tabBar)
    }
    /// The open sheet is a half sheet, and the window is wide enough to show it beside the screen.
    private var beside: Bool { sizeClass == .regular && model.sheet != nil && model.sheet == model.halfSheet }

    /// Set on the window, so that bars, sheets and menus change with it.
    private func dress() {
        let style: UIUserInterfaceStyle = switch live.settingsTheme {
        case "light": .light
        case "dark": .dark
        default: .unspecified
        }
        for case let scene as UIWindowScene in UIApplication.shared.connectedScenes {
            for window in scene.windows {
                window.overrideUserInterfaceStyle = style
                window.traitOverrides.layoutDirection = live.rightToLeft ? .rightToLeft : .leftToRight
            }
        }
    }
}

/// Tells the model whether the app is in front. It is a view of its own so that only this is worked out again when that changes.
private struct Phase: View {
    @Environment(AppModel.self) private var model
    @Environment(\.scenePhase) private var phase
    var body: some View {
        Color.clear.onChange(of: phase, initial: true) { model.awake(phase != .background) }
    }
}

/// The tabs, and the sheet over them.
struct AppViewOld: View {
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @Environment(\.scenePhase) private var phase
    @Environment(\.horizontalSizeClass) private var sizeClass

    var body: some View {
        ZStack {
            Palette.background.ignoresSafeArea()
            if model.ready {
                GeometryReader { window in
                    tabs
                        .sheet(item: Binding { beside ? nil : model.sheet } set: { if $0 == nil { model.dismiss() } }) { screen in
                            // Halfway up a phone, so the instrument behind stays in view and in use.
                            let half = screen == model.halfSheet
                            SheetView(root: screen)
                                .presentationDetents(half ? [.medium, .large] : [.large])
                                .presentationBackgroundInteraction(half ? .enabled(upThrough: .medium) : .automatic)
                                .presentationContentInteraction(half ? .scrolls : .automatic)
                        }
                        .environment(\.window, window.size)
                }
                // On an iPad there is room for it beside the screen.
                .inspector(isPresented: Binding { beside } set: { if !$0 { model.dismiss() } }) {
                    if let screen = model.halfSheet { SheetView(root: screen).inspectorColumnWidth(Measure.beside) }
                }
            }
        }
        .tint(Palette.accent)
        .onChange(of: phase, initial: true) { model.awake(phase != .background) }
        .environment(\.locale, live.locale)
        .environment(\.layoutDirection, live.direction)
        .onChange(of: [live.settingsTheme, live.direction == .rightToLeft ? "rtl" : "ltr"], initial: true) { dress() }
    }

    private var tabs: some View {
        let area = model.area
        return TabView(selection: Binding { model.tab } set: { model.show(tab: $0) }) {
            ForEach(area.tabs) { tab in
                Tab(live[tab.title], systemImage: tab.icon.symbol, value: tab.screen) {
                    NavigationStack(path: Binding { model.tab == tab.screen ? model.pages : [] } set: { if model.tab == tab.screen { model.pages = $0 } }) {
                        ScreenView(screen: model.pack.screen(tab.screen), leave: area.leave, fillsWindow: true)
                            .navigationDestination(for: ScreenId.self) { ScreenView(screen: model.pack.screen($0), fillsWindow: true) }
                    }
                }
            }
        }
        // Another area is another set of tabs, not the same one with other names.
        .id(area.id)
        .tabViewStyle(.sidebarAdaptable)
        // The instrument gets the iPad's whole width. The sidebar is a button away.
        .defaultAdaptableTabBarPlacement(.tabBar)
    }
    /// The open sheet is a half sheet, and the window is wide enough to show it beside the screen.
    private var beside: Bool { sizeClass == .regular && model.sheet != nil && model.sheet == model.halfSheet }

    /// Set on the window, so that bars, sheets and menus change with it.
    private func dress() {
        let style: UIUserInterfaceStyle = switch live.settingsTheme {
        case "light": .light
        case "dark": .dark
        default: .unspecified
        }
        for case let scene as UIWindowScene in UIApplication.shared.connectedScenes {
            for window in scene.windows {
                window.overrideUserInterfaceStyle = style
                window.traitOverrides.layoutDirection = live.rightToLeft ? .rightToLeft : .leftToRight
            }
        }
    }
}

/// A sheet, with the screens it leads to pushed inside it.
private struct SheetView: View {
    let root: ScreenId
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live

    var body: some View {
        @Bindable var model = model
        NavigationStack(path: $model.path) {
            sheet(root)
                .navigationDestination(for: ScreenId.self) { sheet($0) }
        }
        .tint(Palette.accent)
    }
    private func sheet(_ screen: ScreenId) -> some View {
        ScreenView(screen: model.pack.screen(screen))
            .toolbar {
                if screen == root {
                    ToolbarItem(placement: .cancellationAction) { Button(role: .close) { model.dismiss() }.accessibilityLabel(live.words(.close)) }
                }
            }
    }
}

extension EnvironmentValues {
    /// The size of the window, less what is beside the screen, which decides how a split is arranged.
    @Entry var window = CGSize.zero
}
