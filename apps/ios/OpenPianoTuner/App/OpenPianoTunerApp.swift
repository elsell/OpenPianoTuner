import SwiftUI

@main
struct OpenPianoTunerApp: App {
    @State private var model = AppModel()

    var body: some Scene {
        WindowGroup {
            if ProcessInfo.processInfo.arguments.contains("-blank") {
                Text(verbatim: "Blank").task { try? await Task.sleep(for: .seconds(4)); model.awake(false) }
            } else if ProcessInfo.processInfo.arguments.contains("-old") {
            AppViewOld()
                .environment(model)
                .environment(model.live)
                .environment(model.pictures)
            } else {
            AppView()
                .environment(model)
                .environment(model.live)
                .environment(model.pictures)
            }
        }
        .commands {
            CommandGroup(replacing: .newItem) {}
            CommandGroup(after: .toolbar) {
                ForEach(Array(model.area.tabs.enumerated()), id: \.element.id) { place, tab in
                    Button(model.live[tab.title], systemImage: tab.icon.symbol) { model.show(tab: tab.screen) }
                        .keyboardShortcut(KeyEquivalent(Character("\(place + 1)")))
                }
            }
        }
    }
}
