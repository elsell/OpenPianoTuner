import AVFoundation
import Synchronization

/// The microphone and the speaker. Everything runs on one queue of its own, because starting sound can hold up a thread.
final class Sound: @unchecked Sendable {
    enum News: Sendable {
        case mic(Mic), soundEnded
    }
    private let report: @Sendable (News) -> Void
    private let queue = DispatchQueue(label: "org.openpianotuner.sound", qos: .userInitiated)
    private let ears = Mutex<Ears?>(nil)

    // Only touched on `queue`.
    private var input: AVAudioEngine?
    private var output: AVAudioEngine?
    private var player: AVAudioPlayerNode?
    private var sounds = 0
    private var wanted = false
    private var inFront = true
    private var interrupted = false

    init(report: @escaping @Sendable (News) -> Void) {
        self.report = report
        let center = NotificationCenter.default
        center.addObserver(forName: AVAudioSession.interruptionNotification, object: nil, queue: nil) { [weak self] note in
            let kind = (note.userInfo?[AVAudioSessionInterruptionTypeKey] as? UInt).flatMap(AVAudioSession.InterruptionType.init(rawValue:))
            guard let self else { return }
            queue.async { self.interruption(began: kind == .began) }
        }
        // Headphones went in or out, or the sound system started over: the old engine has stopped for good.
        for name in [Notification.Name.AVAudioEngineConfigurationChange, AVAudioSession.mediaServicesWereResetNotification] {
            center.addObserver(forName: name, object: nil, queue: nil) { [weak self] _ in
                guard let self else { return }
                queue.async { self.startOver() }
            }
        }
    }

    // MARK: - Listening

    func listen() {
        queue.async { [self] in
            wanted = true
            AVAudioApplication.requestRecordPermission { [self] allowed in
                queue.async { [self] in
                    if allowed { open() } else { wanted = false; report(.mic(.refused)) }
                }
            }
        }
    }
    func stopListening() {
        queue.async { [self] in
            wanted = false
            shut()
            rest()
        }
    }
    /// Everything the microphone has heard since last asked.
    func heard() -> (samples: [Float], rate: Double)? {
        guard let ears = self.ears.withLock({ $0 }) else { return nil }
        let samples = ears.take()
        return samples.isEmpty ? nil : (samples, ears.rate)
    }
    /// The app came to the front, or left it. It only listens while it can be seen.
    func awake(_ awake: Bool) {
        queue.async { [self] in
            guard awake != inFront else { return }
            inFront = awake
            if awake { open() } else { shut(); hush(); rest() }
        }
    }

    private func open() {
        guard wanted, inFront, !interrupted, input == nil else { return }
        do {
            let session = AVAudioSession.sharedInstance()
            // Measurement mode leaves the sound alone: no gain riding, no noise removal. A2DP headphones may play, but the
            // microphone stays the device's own.
            try session.setCategory(.playAndRecord, mode: .measurement, options: [.defaultToSpeaker, .allowBluetoothA2DP])
            try? session.setAllowHapticsAndSystemSoundsDuringRecording(true)
            try? session.setPreferredSampleRate(48_000)
            try? session.setPreferredIOBufferDuration(0.01)
            try session.setActive(true)

            let engine = AVAudioEngine()
            let format = engine.inputNode.outputFormat(forBus: 0)
            guard format.sampleRate > 0, format.channelCount > 0 else { throw CocoaError(.featureUnsupported) }
            let new = Ears(rate: format.sampleRate)
            let sink = AVAudioSinkNode { _, frames, buffers in
                if let first = buffers.pointee.mBuffers.mData { new.hear(first.assumingMemoryBound(to: Float.self), Int(frames)) }
                return noErr
            }
            engine.attach(sink)
            engine.connect(engine.inputNode, to: sink, format: format)
            engine.prepare()
            try engine.start()
            Probe.note("mic open at \(format.sampleRate)")
            input = engine
            ears.withLock { $0 = new }
            report(.mic(.on))
        } catch {
            Probe.note("mic failed \(error)")
            Log.app.error("Could not start the microphone: \(error)")
            wanted = false
            report(.mic(.off))
        }
    }
    private func shut() {
        guard let engine = input else { return }
        Probe.note("mic shut")
        engine.stop()
        input = nil
        ears.withLock { $0 = nil }
        report(.mic(.off))
    }

    // MARK: - Playing

    func play(_ samples: [Float], rate: Double) {
        queue.async { [self] in
            hush()
            sounds += 1
            let sound = sounds
            do {
                let session = AVAudioSession.sharedInstance()
                if input == nil { try session.setCategory(.playback) }
                try session.setActive(true)
                guard let format = AVAudioFormat(standardFormatWithSampleRate: rate, channels: 1), !samples.isEmpty,
                      let buffer = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(samples.count)), let room = buffer.floatChannelData?[0]
                else { throw CocoaError(.featureUnsupported) }
                samples.withUnsafeBufferPointer { room.update(from: $0.baseAddress!, count: samples.count) }
                buffer.frameLength = buffer.frameCapacity

                let engine = AVAudioEngine(), node = AVAudioPlayerNode()
                engine.attach(node)
                engine.connect(node, to: engine.mainMixerNode, format: format)
                try engine.start()
                node.scheduleBuffer(buffer, completionCallbackType: .dataPlayedBack) { [weak self] _ in
                    guard let self else { return }
                    queue.async { self.ended(sound) }
                }
                node.play()
                (output, player) = (engine, node)
            } catch {
                Log.app.error("Could not play a sound: \(error)")
                report(.soundEnded)
            }
        }
    }
    func stopPlaying() {
        queue.async { [self] in
            hush()
            rest()
        }
    }
    private func ended(_ sound: Int) {
        guard sound == sounds, output != nil else { return }
        hush()
        rest()
        report(.soundEnded)
    }
    private func hush() {
        player?.stop()
        output?.stop()
        (output, player) = (nil, nil)
    }

    // MARK: - The device

    private func interruption(began: Bool) {
        interrupted = began
        if began { shut(); hush() } else { open() }
    }
    private func startOver() {
        Probe.note("sound changed")
        // Only an engine that has stopped needs it: the speaker's engine reports its own changes here too.
        if let input, !input.isRunning { shut(); open() }
        if let output, !output.isRunning { ended(sounds) }
    }
    /// Lets other apps' sound come back once nothing here needs it.
    private func rest() {
        guard input == nil, output == nil else { return }
        try? AVAudioSession.sharedInstance().setActive(false, options: .notifyOthersOnDeactivation)
    }
}

/// Passes samples from the sound thread, which must never wait, to whoever asks for them.
private final class Ears: @unchecked Sendable {
    let rate: Double
    private let room = 1 << 17
    private let samples: UnsafeMutablePointer<Float>
    private let written = Atomic<Int>(0)
    private let taken = Atomic<Int>(0)

    init(rate: Double) {
        self.rate = rate
        samples = .allocate(capacity: room)
        samples.initialize(repeating: 0, count: room)
    }
    deinit { samples.deallocate() }

    func hear(_ new: UnsafePointer<Float>, _ count: Int) {
        let start = written.load(ordering: .relaxed)
        guard start - taken.load(ordering: .acquiring) + count <= room else { return }
        for i in 0..<count { samples[(start + i) & (room - 1)] = new[i] }
        written.store(start + count, ordering: .releasing)
    }
    func take() -> [Float] {
        let start = taken.load(ordering: .relaxed), end = written.load(ordering: .acquiring)
        let heard = (start..<end).map { samples[$0 & (room - 1)] }
        taken.store(end, ordering: .releasing)
        return heard
    }
}
