import Network
import OSLog
import QuartzCore
import UIKit

enum Log {
    static let app = Logger(subsystem: "org.openpianotuner.app", category: "app")
}

/// Runs the core on one background queue, in the order things happen, and asks it for a frame each time the screen draws one.
@MainActor final class CoreRunner {
    nonisolated let records = Records()
    private nonisolated let queue = DispatchQueue(label: "org.openpianotuner.core", qos: .userInteractive)
    private nonisolated let core: Core
    private let network = NWPathMonitor()
    private var sound: Sound?
    private var take: ((Tick) -> Void)?
    private var link: CADisplayLink?
    /// A frame is being worked out. The next one waits for it, so a slow strike never builds up a queue of frames.
    private var busy = false

    init() { core = Core(device: .here) }

    /// Whether frames are asked for.
    var running: Bool {
        get { link?.isPaused == false }
        set { link?.isPaused = !newValue }
    }

    func start(hearing sound: Sound, _ take: @escaping (Tick) -> Void) {
        self.sound = sound
        self.take = take
        queue.async { [core, records] in core.restore(records: records.all() + Secrets.all()) }
        // mobile data, or someone's hotspot: sounds and photos wait for a better line
        network.pathUpdateHandler = { @Sendable [core] path in
            if path.status == .satisfied { core.metered(metered: path.isExpensive) }
        }
        network.start(queue: queue)
        let link = CADisplayLink(target: FrameTarget { [weak self] in self?.frame() }, selector: #selector(FrameTarget.step))
        link.preferredFrameRateRange = CAFrameRateRange(minimum: 30, maximum: 60, preferred: 60)
        link.add(to: .main, forMode: .common)
        self.link = link
    }
    func act(_ action: String) {
        queue.async { [core] in core.act(action: action) }
    }
    func refuseScreens() {
        queue.async { [core] in core.refuseScreens() }
    }
    func place(_ drawing: DrawingName, _ size: CGSize) {
        queue.async { [core] in core.place(drawing: drawing.rawValue, width: Float(size.width), height: Float(size.height)) }
    }
    /// Asks a server for the core, and always answers it.
    func fetch(_ request: Request) {
        Task { [queue, core] in
            let (status, body) = await Server.answer(to: request)
            queue.async { core.answered(id: request.id, status: status, body: body) }
        }
    }
    /// Reads a photo or a sound the core asked for, and always answers it.
    func load(_ key: String) {
        records.read(key) { [queue, core] file in queue.async { core.loaded(key: key, blob: file) } }
    }
    nonisolated func mayRemind(_ yes: Bool) {
        queue.async { [core] in core.mayRemind(yes: yes) }
    }
    func photo(_ answer: PhotoAsker.Answer) {
        queue.async { [core] in
            switch answer {
            case .photo(let jpeg): core.photo(jpeg: jpeg)
            case .unreadable: core.noPhoto(cameraRefused: false)
            case .refused: core.noPhoto(cameraRefused: true)
            }
        }
    }
    func cameBack(_ address: String) {
        queue.async { [core] in core.cameBack(address: address) }
    }
    func opened(_ file: Data) {
        queue.async { [core] in core.opened(data: file) }
    }
    nonisolated func pass(_ news: Sound.News) {
        queue.async { [core] in
            switch news {
            case .mic(let mic): core.mic(mic: mic)
            case .soundEnded: core.soundEnded()
            }
        }
    }

    private func frame() {
        guard !busy else { return Probe.add("skipped") }
        busy = true
        queue.async { [weak self, core, sound] in
            if let heard = sound?.heard() { Probe.add("samples", Double(heard.samples.count)); Probe.time("hear") { core.hear(samples: Data(floats: heard.samples), rate: heard.rate) } }
            let tick = Probe.time("tick") { core.tick(now: Date.now.timeIntervalSince1970 * 1000) }
            Probe.add("pictures", Double(tick.pictures.count)); if let s = tick.state { Probe.add("state#"); Probe.add("state_bytes", Double(s.utf8.count)) }
            Task { @MainActor [weak self] in
                self?.busy = false
                Probe.time("take") { self?.take?(tick) }
            }
        }
    }
}

/// A display link holds on to its target, so it gets this instead of the runner.
@MainActor private final class FrameTarget: NSObject {
    private let frame: () -> Void
    init(_ frame: @escaping () -> Void) { self.frame = frame }
    @objc func step() { frame() }
}

@MainActor private extension Device {
    static var here: Device {
        let version = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? ""
        let hours = DateFormatter.dateFormat(fromTemplate: "j", options: 0, locale: .current) ?? ""
        // words-ok: the name of the app, the same in every language
        return Device(app: "Open Piano Tuner \(version)", minutesFromUtc: Int32(TimeZone.current.secondsFromGMT() / 60), clock24Hours: !hours.contains("a"), languages: Locale.preferredLanguages, camera: PhotoAsker.hasCamera)
    }
}

/// The core passes lists of numbers as raw 32-bit floats, little-endian like every Apple device.
extension Data {
    init(floats: [Float]) { self = floats.withUnsafeBytes { Data($0) } }
    var floats: [Float] { [Float](unsafeUninitializedCapacity: count / 4) { room, used in _ = copyBytes(to: room); used = count / 4 } }
}
