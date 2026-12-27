import UserNotifications

/// Shows the core's reminders at their times, also when the app is closed, and tells when one was tapped.
@MainActor final class Reminders: NSObject, UNUserNotificationCenterDelegate {
    /// A reminder was tapped.
    var opened: (() -> Void)?
    private let center = UNUserNotificationCenter.current()

    /// Has to be there before the app has started, or the tap that started it is lost.
    override init() {
        super.init()
        center.delegate = self
    }
    func ask(_ answer: @escaping @Sendable (Bool) -> Void) {
        center.requestAuthorization(options: [.alert, .sound]) { yes, _ in answer(yes) }
    }
    /// These and no others.
    func set(_ all: [Reminder]) {
        center.removeAllPendingNotificationRequests()
        for reminder in all {
            let content = UNMutableNotificationContent()
            content.title = reminder.title
            content.body = reminder.text
            content.sound = .default
            let time = Calendar.current.dateComponents([.year, .month, .day, .hour, .minute], from: Date(timeIntervalSince1970: reminder.at / 1000))
            center.add(UNNotificationRequest(identifier: "due \(Int(reminder.at))", content: content, trigger: UNCalendarNotificationTrigger(dateMatching: time, repeats: false)))
        }
    }

    // With these two written as `async`, iOS would get its answer on another thread than it wants, and stop the app.
    nonisolated func userNotificationCenter(_ center: UNUserNotificationCenter, didReceive response: UNNotificationResponse, withCompletionHandler done: @escaping () -> Void) {
        Task { @MainActor in opened?() }
        done()
    }
    /// The person is in the app, and sees there who is due. A banner does no harm.
    nonisolated func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification,
                                            withCompletionHandler done: @escaping (UNNotificationPresentationOptions) -> Void) {
        done([.banner, .list])
    }
}
