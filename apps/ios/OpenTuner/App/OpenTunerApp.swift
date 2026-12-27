import SwiftUI

@main
struct OpenTunerApp: App {
    @State private var model = AppModel()

    var body: some Scene {
        WindowGroup {
            AppView()
                .environment(model)
                .environment(model.live)
                .environment(model.pictures)
        }
        .commands {
            CommandGroup(replacing: .newItem) {}
            CommandGroup(after: .toolbar) {
                ForEach(Array(model.pack.area(of: model.tab).tabs.enumerated()), id: \.element.id) { place, tab in
                    Button(model.live[tab.title], systemImage: tab.icon.symbol) { model.show(tab: tab.screen) }
                        .keyboardShortcut(KeyEquivalent(Character("\(place + 1)")))
                }
            }
        }
    }
}
