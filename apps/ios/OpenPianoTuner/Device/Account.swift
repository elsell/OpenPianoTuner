import AuthenticationServices
import Foundation
import Security

/// The one way out to a server. It keeps nothing, sends no cookies and goes nowhere but where it was told.
enum Server {
    private final class NoRedirects: NSObject, URLSessionTaskDelegate {
        func urlSession(_: URLSession, task _: URLSessionTask, willPerformHTTPRedirection _: HTTPURLResponse, newRequest _: URLRequest) async -> URLRequest? { nil }
    }
    private static let session: URLSession = {
        let ways = URLSessionConfiguration.ephemeral
        ways.httpCookieAcceptPolicy = .never
        ways.httpShouldSetCookies = false
        ways.urlCache = nil
        ways.timeoutIntervalForRequest = 30
        return URLSession(configuration: ways, delegate: NoRedirects(), delegateQueue: nil)
    }()

    /// No status means that no answer came.
    static func answer(to request: Request) async -> (status: UInt16?, body: Data) {
        guard let url = URL(string: request.url) else { return (nil, Data()) }
        var asked = URLRequest(url: url)
        asked.httpMethod = request.method
        asked.allHTTPHeaderFields = request.headers
        if !request.body.isEmpty { asked.httpBody = request.body }
        guard let (body, answer) = try? await session.data(for: asked), let status = (answer as? HTTPURLResponse)?.statusCode else { return (nil, Data()) }
        return (UInt16(clamping: status), body)
    }
}

/// What only this device may know, in the Keychain, and in no backup.
enum Secrets {
    private static let service = "org.openpianotuner.secrets"
    // names-ok: what versions before 0.18.0 called it
    private static let oldService = "org.opentuner.secrets"
    private static func item(_ key: String) -> [CFString: Any] { [kSecClass: kSecClassGenericPassword, kSecAttrService: service, kSecAttrAccount: key] }

    static func all() -> [SavedRecord] {
        // Does nothing once there are none by the old name.
        SecItemUpdate([kSecClass: kSecClassGenericPassword, kSecAttrService: oldService] as CFDictionary, [kSecAttrService: service] as CFDictionary)
        let ask: [CFString: Any] = [kSecClass: kSecClassGenericPassword, kSecAttrService: service, kSecMatchLimit: kSecMatchLimitAll, kSecReturnAttributes: true, kSecReturnData: true]
        var found: CFTypeRef?
        guard SecItemCopyMatching(ask as CFDictionary, &found) == errSecSuccess, let items = found as? [[CFString: Any]] else { return [] }
        return items.compactMap { item in
            guard let key = item[kSecAttrAccount] as? String, let data = item[kSecValueData] as? Data else { return nil }
            return SavedRecord(key: key, text: String(decoding: data, as: UTF8.self), blob: Data())
        }
    }
    static func save(_ key: String, _ text: String) {
        delete(key)
        var new = item(key)
        new[kSecValueData] = Data(text.utf8)
        new[kSecAttrAccessible] = kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly
        let status = SecItemAdd(new as CFDictionary, nil)
        if status != errSecSuccess { Log.app.error("The Keychain took nothing: \(status)") }
    }
    static func delete(_ key: String) { SecItemDelete(item(key) as CFDictionary) }
}

/// The server's own sign-in page, in the system's own window for it.
@MainActor final class SignInPage: NSObject, ASWebAuthenticationPresentationContextProviding {
    private var open: ASWebAuthenticationSession?

    /// `done` gets the address the page came back to, or an empty one when the person closed it.
    func show(_ page: String, back: String, done: @escaping @MainActor (String) -> Void) {
        guard let page = URL(string: page), let scheme = URL(string: back)?.scheme else { return done("") }
        let session = ASWebAuthenticationSession(url: page, callback: .customScheme(scheme)) { address, _ in
            Task { @MainActor in done(address?.absoluteString ?? "") }
        }
        session.presentationContextProvider = self
        session.prefersEphemeralWebBrowserSession = true
        open = session
        if !session.start() { done("") }
    }
    func presentationAnchor(for _: ASWebAuthenticationSession) -> ASPresentationAnchor {
        let scenes = UIApplication.shared.connectedScenes.compactMap { $0 as? UIWindowScene }
        return scenes.compactMap(\.keyWindow).first ?? scenes.first.map { ASPresentationAnchor(windowScene: $0) } ?? ASPresentationAnchor()
    }
}
