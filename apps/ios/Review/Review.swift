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

    func testSideways() {
        XCUIDevice.shared.orientation = .landscapeLeft
        for screen in ["tune", "sweep", "check", "octave", "client", "settings"] {
            app.launchArguments = ["-screen", screen]
            app.launch()
            _ = app.buttons["Settings"].firstMatch.waitForExistence(timeout: 20)
            Thread.sleep(forTimeInterval: 1.5)
            keep("sideways-\(screen)")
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
