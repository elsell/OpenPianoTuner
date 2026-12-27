// Generated from design/. Change it there, then run `npm run generate`.

import SwiftUI
import UIKit

/// The only colours in the app.
enum Palette {
    static let background = dynamic(0xF4F4F1, 0x0B0C0D)
    static let surface = dynamic(0xFFFFFF, 0x17191B)
    static let surfaceSunken = dynamic(0xEAEAE6, 0x101213)
    static let line = dynamic(0xD9D9D4, 0x2C3034)
    static let text = dynamic(0x141516, 0xF1F1EE)
    static let textSecondary = dynamic(0x53575B, 0xA9ADB1)
    static let textMuted = dynamic(0x6B6F73, 0x82878C)
    static let accent = dynamic(0x1B5FBF, 0x6FA8FF)
    static let onAccent = dynamic(0xFFFFFF, 0x08111F)
    static let good = dynamic(0x14763A, 0x46C262)
    static let near = dynamic(0x9C5400, 0xE6A63C)
    static let off = dynamic(0xC1231B, 0xFF6257)
    static let inverse = dynamic(0x141516, 0xF1F1EE)
    static let scrim = dynamic(0x141516, 0x000000)
    static let onInverse = dynamic(0xFFFFFF, 0x0B0C0D)
    static let heat0 = dynamic(0x0E1011, 0x0E1011)
    static let heat1 = dynamic(0x143C6E, 0x143C6E)
    static let heat2 = dynamic(0x1E9696, 0x1E9696)
    static let heat3 = dynamic(0xE6C35C, 0xE6C35C)
    static let heat4 = dynamic(0xFFFFF0, 0xFFFFF0)
    static let paper = dynamic(0xFFFFFF, 0xFFFFFF)
    static let print = dynamic(0x0E1011, 0x0E1011)
    /// Drawings from the core name colours by position.
    static let all: [Color] = [background, surface, surfaceSunken, line, text, textSecondary, textMuted, accent, onAccent, good, near, off, inverse, scrim, onInverse, heat0, heat1, heat2, heat3, heat4, paper, print]
    private static func dynamic(_ light: UInt32, _ dark: UInt32) -> Color {
        Color(uiColor: UIColor { $0.userInterfaceStyle == .dark ? UIColor(hex: dark) : UIColor(hex: light) })
    }
}
private extension UIColor {
    convenience init(hex: UInt32) { self.init(red: CGFloat(hex >> 16 & 255) / 255, green: CGFloat(hex >> 8 & 255) / 255, blue: CGFloat(hex & 255) / 255, alpha: 1) }
}
extension Tone {
    var color: Color {
        switch self {
        case .plain: Palette.text
        case .secondary: Palette.textSecondary
        case .muted: Palette.textMuted
        case .accent: Palette.accent
        case .good: Palette.good
        case .near: Palette.near
        case .off: Palette.off
        }
    }
}
extension Space {
    var points: CGFloat {
        switch self {
        case .`none`: 0
        case .xs: 4
        case .s: 8
        case .m: 12
        case .l: 16
        case .xl: 24
        }
    }
}
enum Radius { static let control: CGFloat = 10; static let panel: CGFloat = 16 }
enum Touch { static let least: CGFloat = 44 }

/// Text roles, on the system's own text styles so the reader's size setting works.
enum TypeRole: Int, CaseIterable {
    case note, reading, amount, title, headline, value, body, detail, label, chart
    var font: Font {
        switch self {
        case .note: .system(size: 144, weight: .bold)
        case .reading: .system(size: 96, weight: .semibold).monospacedDigit()
        case .amount: .system(.largeTitle, weight: .bold).monospacedDigit()
        case .title: .system(.title2, weight: .bold)
        case .headline: .system(.headline, weight: .semibold)
        case .value: .system(.headline, weight: .semibold).monospacedDigit()
        case .body: .system(.body, weight: .regular)
        case .detail: .system(.subheadline, weight: .regular)
        case .label: .system(.caption, weight: .semibold)
        case .chart: .system(.caption2, weight: .medium).monospacedDigit()
        }
    }
    /// The largest size of a role that shrinks to fit, or the size a drawing starts from.
    var points: CGFloat {
        switch self {
        case .note: 144
        case .reading: 96
        case .amount: 44
        case .title: 22
        case .headline: 17
        case .value: 17
        case .body: 16
        case .detail: 14
        case .label: 12
        case .chart: 11
        }
    }
}
extension IconName {
    var symbol: String {
        switch self {
        case .home: "house"
        case .sweep: "pianokeys"
        case .tune: "tuningfork"
        case .check: "ear"
        case .octave: "arrow.left.and.right"
        case .client: "person.text.rectangle"
        case .settings: "gearshape"
        case .piano: "pianokeys"
        case .previous: "chevron.backward"
        case .next: "chevron.forward"
        case .skip: "forward.end"
        case .mic: "mic"
        case .recording: "waveform"
        case .lock: "lock"
        case .unlock: "lock.open"
        case .play: "play.fill"
        case .stop: "stop.fill"
        case .add: "plus"
        case .share: "square.and.arrow.up"
        case .more: "ellipsis"
        case .restart: "arrow.counterclockwise"
        case .close: "xmark"
        case .down: "chevron.down"
        case .checkMark: "checkmark"
        case .warning: "exclamationmark.triangle"
        case .info: "info.circle"
        case .methods: "chart.xyaxis.line"
        case .plan: "checklist"
        case .move: "arrowshape.turn.up.forward"
        case .history: "clock.arrow.circlepath"
        case .test: "play.circle"
        case .selfCheck: "stethoscope"
        case .present: "rectangle.inset.filled.and.person.filled"
        case .larger: "arrow.up.left.and.arrow.down.right"
        case .smaller: "arrow.down.right.and.arrow.up.left"
        case .whole: "minus.magnifyingglass"
        case .gift: "gift"
        case .account: "person.crop.circle"
        case .people: "person.2"
        case .person: "person"
        case .calendar: "calendar"
        case .activity: "list.bullet.clipboard"
        case .note: "square.and.pencil"
        case .edit: "pencil"
        case .money: "banknote"
        case .invoice: "doc.text"
        case .estimate: "doc.text.magnifyingglass"
        case .repeat: "repeat"
        case .copy: "doc.on.doc"
        case .undo: "arrow.uturn.backward"
        case .remind: "bell"
        case .report: "chart.bar"
        case .price: "tag"
        case .discount: "percent"
        case .payPlan: "calendar.badge.clock"
        case .wallet: "wallet.bifold"
        case .shop: "storefront"
        case .preview: "eye"
        case .open: "arrow.up.forward.app"
        case .camera: "camera"
        case .photo: "photo.on.rectangle"
        }
    }
}
