import SwiftUI
import UniformTypeIdentifiers

/// Joins the core to the screens: what it says goes into `live` and `pictures`, what is touched goes back to it, and what only
/// the app can do is done here.
@MainActor @Observable final class AppModel {
    /// The screens this app came with, and the ones that count now.
    @ObservationIgnored private let own: Pack
    private(set) var pack: Pack
    @ObservationIgnored let live = LiveState()
    @ObservationIgnored let pictures = Pictures()
    @ObservationIgnored let fits = Fits()
    @ObservationIgnored private let core: CoreRunner
    @ObservationIgnored private let sound: Sound
    @ObservationIgnored private let signInPage = SignInPage()
    @ObservationIgnored private let photos = PhotoAsker()
    @ObservationIgnored private let reminders = Reminders()
    @ObservationIgnored private let knock = UIImpactFeedbackGenerator(style: .rigid)

    /// Nothing is drawn until the core has said what there is to show.
    private(set) var ready = false
    private(set) var tab: ScreenId
    /// The screens opened from the tab that stand in its own place, the newest last.
    var pages: [ScreenId] = []
    /// The open sheet, and the screens opened from inside it.
    private(set) var sheet: ScreenId?
    /// The half sheet among them. It stays until another sheet opens, so it has something to show while it slides away.
    private(set) var halfSheet: ScreenId?
    var path: [ScreenId] = []
    /// Goes up when new pictures of photos were saved, for whoever waits for one.
    private(set) var photosKept = 0

    init() {
        guard let url = Bundle.main.url(forResource: "screens", withExtension: "json"), let pack = try? JSONDecoder().decode(Pack.self, from: Data(contentsOf: url)) else {
            fatalError("screens.json doesn't match this app. Run `npm run generate` in design/.")
        }
        Probe.begin()
        own = pack
        self.pack = pack
        tab = pack.app.start
        let core = CoreRunner()
        self.core = core
        sound = Sound { core.pass($0) }
        pictures.placed = { core.place($0, $1) }
        #if DEBUG
        if let sample = Self.argument("sample") { core.records.replace(with: URL(filePath: sample)) }
        #endif
        core.start(hearing: sound) { [weak self] in self?.take($0) }
        show(tab: tab)
        reminders.begin { [weak self] in self?.act(ActionCall(.appOpen, ["screen": .text($0)])) }
    }

    func act(_ action: ActionCall) { core.act(action.json) }

    /// The part of the app that the tab is in: its tabs, and the way out of it.
    var area: AppArea { pack.app.area(of: tab) }

    func show(tab: ScreenId) {
        self.tab = tab
        pages = []
        act(ActionCall(.appTab, ["tab": .text(tab.rawValue)]))
    }

    /// The app is in front, or it has gone away.
    func awake(_ awake: Bool) {
        Probe.note(awake ? "awake" : "away")
        core.running = awake
        sound.awake(awake)
    }

    /// The person put the sheet away themselves.
    func dismiss() {
        guard sheet != nil else { return }
        close()
        act(ActionCall(.appClose))
    }

    private func take(_ tick: Tick) {
        if let words = tick.words {
            fits.forget()
            do { try live.speak(Data(words.utf8)) } catch { assertionFailure("The core sent words this app can't read: \(error)") }
        }
        if let screens = tick.screens {
            fits.forget()
            do { pack = try own.with(screens) } catch {
                Log.app.error("The core sent screens this app can't show: \(error)")
                core.refuseScreens()
            }
        }
        if let state = tick.state {
            do { try live.apply(Data(state.utf8)) } catch { assertionFailure("The core sent state this app can't read: \(error)") }
        }
        for picture in tick.pictures { pictures.show(picture) }
        for effect in tick.effects { perform(effect) }
        guard !ready else { return }
        ready = true
        #if DEBUG
        Task { await review() }
        #endif
    }

    private func perform(_ effect: Effect) {
        switch effect {
        case .save(let record): core.records.save(record) { @Sendable [weak self] in Task { @MainActor [weak self] in self?.photosKept += 1 } }
        case .load(let key): core.load(key)
        case .askToRemind: reminders.ask { [core] yes in core.mayRemind(yes) }
        case .remind(let all): reminders.set(all)
        case .takePhoto(let camera): photos.ask(camera: camera) { [core] in core.photo($0) }
        case .delete(let key): core.records.delete(key)
        case .saveSecret(let key, let text): Secrets.save(key, text)
        case .deleteSecret(let key): Secrets.delete(key)
        case .fetch(let request): core.fetch(request)
        case .signIn(let page, let back): signInPage.show(page, back: back) { [core] in core.cameBack($0) }
        case .startMic: sound.listen()
        case .stopMic: sound.stopListening()
        case .play(let samples, let rate): sound.play(samples.floats, rate: rate)
        case .stopSound: sound.stopPlaying()
        case .knock: knock.impactOccurred()
        case .open(let screen): if let screen = ScreenId(rawValue: screen) { open(screen) }
        case .close: close()
        case .back:
            if sheet == nil { _ = pages.popLast() } else if path.popLast() == nil { close() }
        case .reach(let contact): contact.open()
        case .showTab(let screen):
            close()
            if let screen = ScreenId(rawValue: screen) { show(tab: screen) }
        case .share(let files, let cover): ShareSheet.show(files, cover)
        case .pickFile: FilePicker.show { [core] in core.opened($0) }
        case .ask(let question): QuestionAlert.show(question) { [weak self] yes in self?.act(ActionCall(.appAnswer, ["yes": .bool(yes)])) }
        case .stayAwake(let on): UIApplication.shared.isIdleTimerDisabled = on
        }
    }

    private func open(_ screen: ScreenId) {
        if pack.screen(screen).opensAs == .tab {
            close()
            show(tab: screen)
        } else if sheet == nil, area.leave == nil, pack.screen(screen).opensAs == .page {
            // Over an area that one leaves again, the tuning, a page is a sheet too, so that what it was opened from stays.
            if let place = pages.firstIndex(of: screen) { pages.removeSubrange((place + 1)...) } else { pages.append(screen) }
        } else if sheet == nil {
            path = []
            halfSheet = pack.screen(screen).opensAs == .halfSheet ? screen : nil
            sheet = screen
        } else if sheet == screen {
            path = []
        } else if let place = path.firstIndex(of: screen) {
            path.removeSubrange((place + 1)...)
        } else {
            path.append(screen)
        }
    }
    private func close() {
        sheet = nil
    }

    #if DEBUG
    /// For looking at the app from a script: `-screen check` opens a screen, `-act '{"do":"check.strike"}'` does one thing on it,
    /// `-tab tune` goes to a tab first. Several go on lines of their own. `-every 5` does the first again every five seconds, and `-sample records.json` replaces everything saved with what is in that file.
    private func review() async {
        try? await Task.sleep(for: .milliseconds(500)) // a sheet asked for before its window is there may never open
        if let tab = Self.argument("tab").flatMap({ ScreenId(rawValue: $0) }) { open(tab) }
        if let screen = Self.argument("screen").flatMap({ ScreenId(rawValue: $0) }) {
            // the core says what a sheet is about, as when it is opened by hand
            if pack.screen(screen).opensAs == .tab { open(screen) } else { act(ActionCall(.appOpen, ["screen": .text(screen.rawValue)])) }
        }
        if let times = Self.argument("cycle").flatMap({ Int($0) }) { Task { await cycle(times) } }
        guard let action = Self.argument("act") else { return isReady() }
        let actions = action.components(separatedBy: "\n")
        for (i, action) in actions.enumerated() {
            if i > 0 { try? await Task.sleep(for: .milliseconds(700)) } // so that what the one before opened is there
            core.act(action)
        }
        isReady()
        guard let every = Self.argument("every").flatMap({ Double($0) }) else { return }
        while !Task.isCancelled {
            try? await Task.sleep(for: .seconds(every))
            core.act(actions[0])
        }
    }
    private func cycle(_ times: Int) async {
        try? await Task.sleep(for: .seconds(15))
        Probe.note("cycle begins")
        for _ in 0..<times {
            for screen in ["check", "tune", "octave", "sweep", "tune", "today", "tune"] {
                core.act("{\"do\":\"app.open\",\"screen\":\"\(screen)\"}")
                try? await Task.sleep(for: .milliseconds(600))
            }
        }
        Probe.note("cycle over")
    }
    private func isReady() {
        try? Data().write(to: .temporaryDirectory.appending(path: "ready")) // review.sh waits for this
    }
    private static func argument(_ name: String) -> String? {
        let all = ProcessInfo.processInfo.arguments
        guard let place = all.firstIndex(of: "-\(name)"), place + 1 < all.count else { return nil }
        return all[place + 1]
    }
    #endif
}

/// Asks before something that can't be undone. It stands over an open sheet too. No button is the default one, so that nobody says yes
/// with the return key before reading; Escape is a no.
@MainActor enum QuestionAlert {
    static func show(_ question: Question, answer: @escaping (Bool) -> Void) {
        guard let top = UIViewController.inFront else { return answer(false) }
        let alert = UIAlertController(title: question.title, message: question.text.isEmpty ? nil : question.text, preferredStyle: .alert)
        alert.addAction(UIAlertAction(title: question.no, style: .cancel) { _ in answer(false) })
        alert.addAction(UIAlertAction(title: question.yes, style: question.destroys ? .destructive : .default) { _ in answer(true) })
        top.present(alert, animated: true)
    }
}

/// The system's own share sheet, for files the core has finished and the words that go with them.
@MainActor enum ShareSheet {
    static func show(_ files: [Export], _ cover: Cover) {
        let folder = URL.temporaryDirectory.appending(path: "share", directoryHint: .isDirectory)
        var written: [URL] = []
        do {
            try? FileManager.default.removeItem(at: folder)
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
            for file in files {
                let url = folder.appending(path: file.name.replacingOccurrences(of: "/", with: "-"))
                try file.data.write(to: url, options: .atomic)
                written.append(url)
            }
        } catch {
            Log.app.error("Could not write the file to share: \(error)")
            return
        }
        guard let top = UIViewController.inFront else { return }
        let share = UIActivityViewController(activityItems: (cover.text.isEmpty ? [] : [CoverWords(cover)]) + (written as [Any]), applicationActivities: nil)
        share.popoverPresentationController?.sourceView = top.view
        share.popoverPresentationController?.sourceRect = CGRect(x: top.view.bounds.midX, y: top.view.bounds.midY, width: 0, height: 0)
        share.popoverPresentationController?.permittedArrowDirections = []
        top.present(share, animated: true)
    }
}

/// Words for mails and messages. Printing a file or keeping it has no use for them.
private final class CoverWords: NSObject, UIActivityItemSource {
    private let cover: Cover
    init(_ cover: Cover) { self.cover = cover }

    func activityViewControllerPlaceholderItem(_: UIActivityViewController) -> Any { cover.text }
    func activityViewController(_: UIActivityViewController, itemForActivityType way: UIActivity.ActivityType?) -> Any? {
        let filesOnly: [UIActivity.ActivityType] = [.airDrop, .print, .saveToCameraRoll, .init("com.apple.DocumentManagerUICore.SaveToFiles")]
        return way.map(filesOnly.contains) == true ? nil : cover.text
    }
    func activityViewController(_: UIActivityViewController, subjectForActivityType _: UIActivity.ActivityType?) -> String { cover.subject }
}

/// The system's own file browser, for one file that someone sent.
@MainActor final class FilePicker: NSObject, UIDocumentPickerDelegate {
    private static var open: FilePicker?
    private let picked: (Data) -> Void
    private init(_ picked: @escaping (Data) -> Void) { self.picked = picked }

    static func show(_ picked: @escaping (Data) -> Void) {
        guard let top = UIViewController.inFront else { return }
        let picker = FilePicker(picked)
        open = picker // the browser itself doesn't hold on to it
        let browser = UIDocumentPickerViewController(forOpeningContentTypes: [.json, .commaSeparatedText, .tabSeparatedText, .plainText], asCopy: true)
        browser.delegate = picker
        top.present(browser, animated: true)
    }
    func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
        Self.open = nil
        guard let url = urls.first else { return }
        do { picked(try Data(contentsOf: url)) } catch { Log.app.error("Could not read the file: \(error)") }
    }
    func documentPickerWasCancelled(_ controller: UIDocumentPickerViewController) { Self.open = nil }
}
