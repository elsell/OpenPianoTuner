import AVFoundation
import ImageIO
import PhotosUI
import SwiftUI
import UniformTypeIdentifiers

/// The pictures of photos, a file each. They aren't read at the start: hundreds of them would fill the memory.
enum PhotoFiles {
    /// What the key of such a record begins with.
    static let key = "image/"
    private static let folder = URL.applicationSupportDirectory.appending(path: "images", directoryHint: .isDirectory)

    static func place(_ id: String) -> URL { folder.appending(path: "\(id).jpg", directoryHint: .notDirectory) }
    static func write(_ jpeg: Data, _ id: String) throws {
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try jpeg.write(to: place(id), options: .atomic)
    }
    /// Read just large enough for this many pixels.
    nonisolated static func open(_ id: String, pixels: Int) async -> UIImage? {
        guard let source = CGImageSourceCreateWithURL(place(id) as CFURL, nil) else { return nil }
        return thumbnail(source, longest: pixels).map { UIImage(cgImage: $0) }
    }

    /// The longest side in points, and the most bytes: with room to spare under what the core takes.
    private static let side = 1600
    private static let bytes = 550_000

    /// A photo as the core takes it: small, turned the right way up, and written anew, so that nothing of where it was taken stays in it.
    nonisolated static func shrunk(_ photo: Data) async -> Data? {
        guard let source = CGImageSourceCreateWithData(photo as CFData, nil) else { return nil }
        var longest = side
        while longest > 64 {
            guard let small = thumbnail(source, longest: longest) else { return nil }
            for quality in [0.8, 0.65, 0.5] {
                let jpeg = NSMutableData()
                guard let file = CGImageDestinationCreateWithData(jpeg, UTType.jpeg.identifier as CFString, 1, nil) else { return nil }
                CGImageDestinationAddImage(file, small, [kCGImageDestinationLossyCompressionQuality: quality] as CFDictionary)
                guard CGImageDestinationFinalize(file) else { return nil }
                if jpeg.length <= bytes { return jpeg as Data }
            }
            longest = longest * 7 / 10
        }
        return nil
    }
    private static func thumbnail(_ source: CGImageSource, longest: Int) -> CGImage? {
        CGImageSourceCreateThumbnailAtIndex(source, 0, [
            kCGImageSourceCreateThumbnailFromImageAlways: true, kCGImageSourceCreateThumbnailWithTransform: true, kCGImageSourceThumbnailMaxPixelSize: longest,
        ] as CFDictionary)
    }
}

/// Shows the system's camera, or its page of the person's own photos, and gives back what came of it.
@MainActor final class PhotoAsker: NSObject {
    enum Answer {
        case photo(Data)
        case unreadable
        /// The person doesn't let this app use the camera.
        case refused
    }
    private var answer: ((Answer) -> Void)?

    static var hasCamera: Bool { UIImagePickerController.isSourceTypeAvailable(.camera) }

    func ask(camera: Bool, _ answer: @escaping (Answer) -> Void) {
        self.answer = answer
        guard camera, Self.hasCamera else { return pick() }
        Task {
            guard await AVCaptureDevice.requestAccess(for: .video) else { return answer(.refused) }
            let camera = UIImagePickerController()
            camera.sourceType = .camera
            camera.delegate = self
            UIViewController.inFront?.present(camera, animated: true)
        }
    }
    private func pick() {
        var wanted = PHPickerConfiguration()
        wanted.filter = .images
        wanted.selectionLimit = 0
        wanted.preferredAssetRepresentationMode = .compatible
        let page = PHPickerViewController(configuration: wanted)
        page.delegate = self
        UIViewController.inFront?.present(page, animated: true)
    }
    private func hand(_ photo: Data?) async {
        let jpeg = if let photo { await PhotoFiles.shrunk(photo) } else { Data?.none }
        answer?(jpeg.map(Answer.photo) ?? .unreadable)
    }
}
extension PhotoAsker: UIImagePickerControllerDelegate, UINavigationControllerDelegate {
    func imagePickerController(_ picker: UIImagePickerController, didFinishPickingMediaWithInfo info: [UIImagePickerController.InfoKey: Any]) {
        let photo = info[.originalImage] as? UIImage
        picker.dismiss(animated: true)
        Task { await hand(photo?.jpegData(compressionQuality: 0.95)) }
    }
    func imagePickerControllerDidCancel(_ picker: UIImagePickerController) { picker.dismiss(animated: true) }
}
extension PhotoAsker: PHPickerViewControllerDelegate {
    func picker(_ picker: PHPickerViewController, didFinishPicking results: [PHPickerResult]) {
        picker.dismiss(animated: true)
        let found = results.map(\.itemProvider)
        Task { for one in found { await hand(await one.photo()) } }
    }
}
@MainActor private extension NSItemProvider {
    func photo() async -> Data? {
        await withCheckedContinuation { done in
            _ = loadDataRepresentation(forTypeIdentifier: UTType.image.identifier) { @Sendable data, _ in done.resume(returning: data) }
        }
    }
}

extension UIViewController {
    /// What is in front of everything else, for a page of the system's own.
    static var inFront: UIViewController? {
        let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        guard var top = scenes.compactMap(\.keyWindow).first?.rootViewController else { return nil }
        while let next = top.presentedViewController, !next.isBeingDismissed { top = next }
        return top
    }
}
