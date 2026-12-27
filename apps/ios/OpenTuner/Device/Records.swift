import Foundation

/// The core's saved things, one file each in Application Support, written whole or not at all.
final class Records: Sendable {
    private struct File: Codable {
        let key: String
        let text: String
        let blob: Data
    }
    private let folder = URL.applicationSupportDirectory.appending(path: "records", directoryHint: .isDirectory)
    private let queue = DispatchQueue(label: "org.opentuner.records", qos: .utility)

    func all() -> [SavedRecord] {
        queue.sync {
            let files = (try? FileManager.default.contentsOfDirectory(at: folder, includingPropertiesForKeys: nil)) ?? []
            return files.compactMap { url in
                do {
                    let file = try PropertyListDecoder().decode(File.self, from: Data(contentsOf: url))
                    return SavedRecord(key: file.key, text: file.text, blob: file.blob)
                } catch {
                    Log.app.error("Could not read a saved record: \(error)")
                    return nil
                }
            }
        }
    }
    /// `photoKept` is called once the picture of a photo can be looked at.
    func save(_ record: SavedRecord, photoKept: (@Sendable () -> Void)? = nil) {
        queue.async { [self] in
            do {
                if let file = Self.file(record.key) {
                    try FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
                    try record.blob.write(to: file, options: .atomic)
                    if record.key.hasPrefix(PhotoFiles.key) { photoKept?() }
                    return
                }
                let coder = PropertyListEncoder()
                coder.outputFormat = .binary
                try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
                try coder.encode(File(key: record.key, text: record.text, blob: record.blob)).write(to: place(record.key), options: .atomic)
            } catch {
                Log.app.error("Could not save a record: \(error)")
            }
        }
    }
    func delete(_ key: String) {
        queue.async { [self] in try? FileManager.default.removeItem(at: Self.file(key) ?? place(key)) }
    }
    /// Reads a photo or a sound.
    func read(_ key: String, _ done: @escaping @Sendable (Data?) -> Void) {
        queue.async { done(Self.file(key).flatMap { try? Data(contentsOf: $0) }) }
    }
    /// Where a photo or a sound is kept: a file each, not read at the start, because thousands of them would fill the memory.
    private static func file(_ key: String) -> URL? {
        if key.hasPrefix(PhotoFiles.key) { return PhotoFiles.place(String(key.dropFirst(PhotoFiles.key.count))) }
        guard key.hasPrefix(sound) else { return nil }
        return sounds.appending(path: "\(key.dropFirst(sound.count)).flac", directoryHint: .notDirectory)
    }
    private static let sound = "sound/"
    private static let sounds = URL.applicationSupportDirectory.appending(path: "sounds", directoryHint: .isDirectory)
    #if DEBUG
    /// Swaps everything saved for made-up records, to look at a piano that has been worked on.
    func replace(with sample: URL) {
        struct Line: Decodable { let key: String, text: String?, jpeg: Data?, sound: Data? }
        do {
            let lines = try JSONDecoder().decode([Line].self, from: Data(contentsOf: sample))
            queue.async { [self] in try? FileManager.default.removeItem(at: folder) }
            for line in lines { save(SavedRecord(key: line.key, text: line.text ?? "", blob: line.jpeg ?? line.sound ?? Data())) }
        } catch {
            Log.app.error("Could not read the sample: \(error)")
        }
    }
    #endif
    private func place(_ key: String) -> URL {
        folder.appending(path: (key.addingPercentEncoding(withAllowedCharacters: .alphanumerics) ?? key) + ".record", directoryHint: .notDirectory)
    }
}
