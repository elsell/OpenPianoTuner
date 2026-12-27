import UIKit

extension Contact {
    /// Opens the phone, messages, mail or a map with this filled in. The person decides there whether anything goes out.
    @MainActor func open() {
        var address = URLComponents()
        switch self {
        case .call(let to):
            address.scheme = "tel"
            address.path = Self.number(to)
        case .text(let to, let text):
            // Messages wants its text after an `&`, which nothing but it understands.
            let body = text.addingPercentEncoding(withAllowedCharacters: .alphanumerics) ?? ""
            return Self.show(URL(string: "sms:\(Self.number(to))" + (body.isEmpty ? "" : "&body=\(body)")))
        case .email(let to, let subject, let text):
            address.scheme = "mailto"
            address.path = to
            address.queryItems = [("subject", subject), ("body", text)].filter { !$0.1.isEmpty }.map { URLQueryItem(name: $0.0, value: $0.1) }
        case .map(let to):
            address.scheme = "https"
            address.host = "maps.apple.com"
            address.path = "/"
            address.queryItems = [URLQueryItem(name: "q", value: to)]
        case .web(let to):
            return Self.show(URL(string: to))
        }
        Self.show(address.url)
    }
    private static func number(_ typed: String) -> String { typed.filter { $0.isASCII && ($0.isNumber || "+*#,;".contains($0)) } }
    private static func show(_ url: URL?) {
        guard let url else { return }
        UIApplication.shared.open(url)
    }
}
