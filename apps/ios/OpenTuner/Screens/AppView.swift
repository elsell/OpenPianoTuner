import SwiftUI

/// The tabs, and the sheet over them.
struct AppView: View {
    @Environment(AppModel.self) private var model
    @Environment(LiveState.self) private var live
    @Environment(\.scenePhase) private var phase

    var body: some View {
        ZStack {
            Palette.background.ignoresSafeArea()
            if model.ready {
                GeometryReader { window in
                    tabs
                        .sheet(item: Binding { halfway ? nil : model.sheet } set: { if $0 == nil { model.dismiss() } }) { SheetView(root: $0) }
                        .environment(\.window, window.size)
                }
                // Beside the screen on an iPad, and halfway up it on a phone, so the instrument behind stays in view and in use.
                .inspector(isPresented: Binding { halfway } set: { if !$0 { model.dismiss() } }) {
                    if let screen = model.halfSheet {
                        SheetView(root: screen)
                            .inspectorColumnWidth(Measure.beside)
                            .presentationDetents([.medium, .large])
                            .presentationBackgroundInteraction(.enabled(upThrough: .medium))
                            .presentationContentInteraction(.scrolls)
                    }
                }
            }
        }
        .tint(Palette.accent)
        .onChange(of: phase, initial: true) { model.awake(phase != .background) }
        .onChange(of: live.settingsTheme, initial: true) { wear(live.settingsTheme) }
    }

    private var tabs: some View {
        TabView(selection: Binding { model.tab } set: { model.show(tab: $0) }) {
            ForEach(model.pack.app.tabs) { tab in
                Tab(tab.title, systemImage: tab.icon.symbol, value: tab.screen) {
                    NavigationStack { ScreenView(screen: model.pack.screen(tab.screen)) }
                }
            }
        }
        .tabViewStyle(.sidebarAdaptable)
        // The instrument gets the iPad's whole width. The sidebar is a button away.
        .defaultAdaptableTabBarPlacement(.tabBar)
    }
    /// The open sheet is a half sheet.
    private var halfway: Bool { model.sheet != nil && model.sheet == model.halfSheet }

    /// Set on the window, so that sheets and menus change with it.
    private func wear(_ theme: String) {
        let style: UIUserInterfaceStyle = switch theme {
        case "light": .light
        case "dark": .dark
        default: .unspecified
        }
        for case let scene as UIWindowScene in UIApplication.shared.connectedScenes {
            for window in scene.windows { window.overrideUserInterfaceStyle = style }
        }
    }
}

/// A sheet, with the screens it leads to pushed inside it.
private struct SheetView: View {
    let root: ScreenId
    @Environment(AppModel.self) private var model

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
                    ToolbarItem(placement: .cancellationAction) { Button(role: .close) { model.dismiss() } }
                }
            }
    }
}

extension EnvironmentValues {
    /// The size of the window, less what is beside the screen, which decides how a split is arranged.
    @Entry var window = CGSize.zero
}
