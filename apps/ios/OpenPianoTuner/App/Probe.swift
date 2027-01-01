import QuartzCore
import Synchronization
import UIKit

/// Trial only: counts what the app does each second, into tmp/probe.log.
enum Probe {
    private static let sums = Mutex<[String: Double]>([:])
    private static let gauges = Mutex<[String: Double]>([:])
    static func add(_ name: String, _ value: Double = 1) { sums.withLock { $0[name, default: 0] += value } }
    static func most(_ name: String, _ value: Double) { sums.withLock { $0[name] = max($0[name] ?? 0, value) } }
    static func gauge(_ name: String, _ by: Double) { gauges.withLock { $0[name, default: 0] += by } }
    @discardableResult static func time<T>(_ name: String, _ work: () -> T) -> T {
        let from = CACurrentMediaTime()
        defer { let ms = (CACurrentMediaTime() - from) * 1000; add(name + "#"); add(name + "_ms", ms); most(name + "_max", ms) }
        return work()
    }
    static func note(_ text: String) { write("-- \(text)") }

    nonisolated(unsafe) private static var file: FileHandle?
    private static let queue = DispatchQueue(label: "probe")
    nonisolated(unsafe) private static var timer: DispatchSourceTimer?
    @MainActor private static var watch: Watch?
    private static let start = CACurrentMediaTime()

    private static func write(_ text: String) {
        let at = CACurrentMediaTime() - start
        queue.async { try? file?.write(contentsOf: Data((String(format: "%7.1f ", at) + text + "\n").utf8)) }
    }
    @MainActor static func begin() {
        let url = URL.temporaryDirectory.appending(path: "probe.log")
        try? Data().write(to: url)
        file = try? FileHandle(forWritingTo: url)
        let t = DispatchSource.makeTimerSource(queue: queue)
        t.schedule(deadline: .now() + 1, repeating: 1)
        t.setEventHandler { @Sendable in
            let all = sums.withLock { s in defer { s = [:] }; return s }, now = gauges.withLock { $0 }
            var use = rusage()
            getrusage(RUSAGE_SELF, &use)
            let cpu = Double(use.ru_utime.tv_sec + use.ru_stime.tv_sec) + Double(use.ru_utime.tv_usec + use.ru_stime.tv_usec) / 1e6
            let words = all.sorted { $0.key < $1.key }.map { "\($0.key)=\(String(format: $0.value == $0.value.rounded() ? "%.0f" : "%.1f", $0.value))" } + now.sorted { $0.key < $1.key }.map { "[\($0.key)=\(Int($0.value))]" }
            write("cpu=\(String(format: "%.2f", cpu)) " + words.joined(separator: " "))
        }
        t.resume()
        timer = t
        let w = Watch()
        w.begin()
        watch = w
    }
    @MainActor private final class Watch: NSObject {
        private var last = 0.0
        func begin() {
            CADisplayLink(target: self, selector: #selector(step)).add(to: .main, forMode: .common)
        }
        @objc func step(_ link: CADisplayLink) {
            let now = CACurrentMediaTime(), gap = (now - last) * 1000
            last = now
            guard gap < 1000 else { return }
            Probe.add("frames")
            if gap > 25 { Probe.add("late") }
            Probe.most("gap_max", gap)
        }
    }
}
