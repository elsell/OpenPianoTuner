import XCTest

/// Touches the app and turns it sideways, so that someone without a Mac can look at what happens. review.sh runs it and keeps
/// the pictures. It is for looking, not a place to collect tests.
@MainActor final class Review: XCTestCase {
    private let app = XCUIApplication()

    override func setUp() async throws { continueAfterFailure = false }

    func testTouches() {
        XCUIDevice.shared.orientation = .portrait
        app.launch()

        let beats = app.buttons["Beats"].firstMatch
        XCTAssert(beats.waitForExistence(timeout: 20), "Tune didn't open")
        beats.tap()
        expect(beats, "isSelected == true", "Beats wasn't chosen")
        keep("touch-1-beats")

        app.buttons["Settings"].firstMatch.tap()
        let theme = app.staticTexts["Theme"].firstMatch
        XCTAssert(theme.waitForExistence(timeout: 10), "Settings didn't open")
        keep("touch-2-settings")
        app.buttons["Tuning methods"].firstMatch.tap()
        XCTAssert(app.navigationBars["Tuning methods"].waitForExistence(timeout: 10), "Tuning methods wasn't pushed")
        keep("touch-3-pushed")
        app.navigationBars.buttons.firstMatch.tap()
        app.buttons["Close"].firstMatch.tap()
        expect(theme, "exists == false", "Settings didn't close")

        app.buttons["Check"].firstMatch.tap()
        XCTAssert(app.staticTexts["Strike both keys together"].waitForExistence(timeout: 10), "The Check tab didn't open")
        keep("touch-4-check")
    }

    func testUpright() throws { try lookAround(.portrait, "upright", audit: true) }
    func testSideways() throws { try lookAround(.landscapeLeft, "sideways", audit: false) }

    /// Pictures of each screen, and in words where everything is and what the system finds wrong with it.
    private func lookAround(_ orientation: UIDeviceOrientation, _ way: String, audit: Bool) throws {
        XCUIDevice.shared.orientation = orientation
        for screen in ["tune", "sweep", "check", "octave", "client", "settings", "testPiano"] {
            app.launchArguments = ["-screen", screen]
            app.launch()
            _ = app.buttons["Settings"].firstMatch.waitForExistence(timeout: 20)
            Thread.sleep(forTimeInterval: 1.5)
            keep("\(way)-\(screen)")
            print("LOOK == \(way) \(screen)")
            for line in app.debugDescription.split(separator: "\n") where line.contains("label:") || line.contains("ScrollView") {
                print("LOOK \(line)")
            }
            guard audit else { continue }
            try app.performAccessibilityAudit(for: [.textClipped, .hitRegion, .contrast, .sufficientElementDescription]) { issue in
                print("LOOK !! \(issue.compactDescription) | \(issue.element?.label ?? "?") | \(issue.element?.frame ?? .zero)")
                return true
            }
        }
        XCUIDevice.shared.orientation = .portrait
    }

    private func expect(_ element: XCUIElement, _ what: String, _ failure: String) {
        let done = XCTNSPredicateExpectation(predicate: NSPredicate(format: what), object: element)
        XCTAssertEqual(XCTWaiter().wait(for: [done], timeout: 10), .completed, failure)
    }
    private func keep(_ name: String) {
        let picture = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        picture.name = name
        picture.lifetime = .keepAlways
        add(picture)
    }
}
