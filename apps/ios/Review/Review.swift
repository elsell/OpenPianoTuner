import XCTest

/// Touches the app and turns it sideways, so that someone without a Mac can look at what happens. review.sh runs it and keeps
/// the pictures. It is for looking, not a place to collect tests.
@MainActor final class Review: XCTestCase {
    private let app = XCUIApplication()

    override func setUp() async throws { continueAfterFailure = false }

    /// What only a finger can show: a choice, a sheet with the screen behind it in use, a screen pushed inside a sheet, a tab.
    func testTouches() {
        XCUIDevice.shared.orientation = .portrait
        app.launch()

        let beats = app.buttons["Beats"].firstMatch, trace = app.buttons["Trace"].firstMatch
        XCTAssert(beats.waitForExistence(timeout: 30), "Tune didn't open")
        beats.tap()
        expect(beats, "isSelected == true", "Beats wasn't chosen")

        app.buttons["Test piano"].firstMatch.tap()
        let strike = app.buttons["Strike"].firstMatch
        XCTAssert(strike.waitForExistence(timeout: 10), "The test piano didn't open")
        strike.tap()
        trace.tap()
        expect(trace, "isSelected == true", "Tune can't be used behind the test piano")
        Thread.sleep(forTimeInterval: 1.5)
        keep("touch-test-piano")
        app.buttons["Close"].firstMatch.tap()
        expect(strike, "exists == false", "The test piano didn't close")

        app.buttons["Settings"].firstMatch.tap()
        let methods = app.buttons["Tuning methods"].firstMatch
        XCTAssert(methods.waitForExistence(timeout: 10), "Settings didn't open")
        methods.tap()
        XCTAssert(app.navigationBars["Tuning methods"].waitForExistence(timeout: 10), "Tuning methods wasn't pushed")
        keep("touch-pushed")
        app.navigationBars.buttons.firstMatch.tap()
        app.buttons["Close"].firstMatch.tap()
        expect(methods, "exists == false", "Settings didn't close")

        app.buttons["Check"].firstMatch.tap()
        XCTAssert(app.staticTexts["Strike both keys together"].waitForExistence(timeout: 10), "The Check tab didn't open")
    }

    /// Every graph of Tune, small, large and brought closer with two fingers, and a swipe from one to the next.
    func testGraphs() {
        XCUIDevice.shared.orientation = .portrait
        app.launchArguments = ["-screen", "tune", "-act", "{\"do\":\"test.strike\"}", "-every", "4"]
        app.launch()
        let whole = app.buttons["Show it whole"].firstMatch
        let graphs = [("Curve", "tuneCurve"), ("Key", ""), ("Time", "timeChart"), ("Spectrum", "spectrum"), ("Spectrogram", "spectrogram"), ("Partials", "partials"), ("Stiffness", "stiffness"),
                      ("Sound", "waveform"), ("One partial", "filtered"), ("Strikes", "onsets"), ("Decisions", ""), ("Trace", "traceBig"), ("Beats", "beatWaveBig")]
        for (i, (name, drawing)) in graphs.enumerated() {
            let larger = app.buttons["Make \(name) larger"].firstMatch, smaller = app.buttons["Make \(name) smaller"].firstMatch
            if i == 0 { XCTAssert(larger.waitForExistence(timeout: 30), "Tune has no graphs") }
            if i > 0 { app.scrollViews.containing(.button, identifier: "Make \(graphs[i - 1].0) larger").firstMatch.swipeLeft() }
            expect(larger, "isHittable == true", "A swipe didn't turn to \(name)")
            Thread.sleep(forTimeInterval: 0.6)
            let number = String(format: "graph-%02d-", i + 1) + name.lowercased().replacingOccurrences(of: " ", with: "-")
            keep(number + "-small")
            let picture = app.descendants(matching: .any)[drawing].firstMatch
            if drawing.isEmpty { larger.tap() } else { picture.tap() }
            XCTAssert(smaller.waitForExistence(timeout: 5), "\(name) didn't get larger")
            Thread.sleep(forTimeInterval: 0.6)
            keep(number + "-large")
            if !drawing.isEmpty {
                picture.pinch(withScale: 2.5, velocity: 2.5)
                XCTAssert(whole.waitForExistence(timeout: 5), "Two fingers didn't bring \(name) closer")
                keep(number + "-zoomed")
                if i == 0 {
                    picture.swipeLeft()
                    XCTAssert(smaller.exists && whole.exists, "A drag on a zoomed graph turned the page")
                    keep(number + "-moved")
                }
                whole.tap()
                expect(whole, "exists == false", "\(name) wasn't shown whole again")
            }
            smaller.tap()
            XCTAssert(larger.waitForExistence(timeout: 5), "\(name) didn't get smaller")
        }
    }

    /// simctl can't turn a device, so these pictures are taken here.
    func testSideways() {
        XCUIDevice.shared.orientation = .landscapeLeft
        for (screen, strike) in [("tune", "test.strike"), ("sweep", ""), ("check", "check.strike"), ("octave", "octave.strike"), ("client", ""), ("testPiano", "test.strike")] {
            app.launchArguments = ["-screen", screen] + (strike.isEmpty ? [] : ["-act", "{\"do\":\"\(strike)\"}"])
            app.launch()
            XCTAssert(app.buttons.firstMatch.waitForExistence(timeout: 30), "The app didn't open")
            Thread.sleep(forTimeInterval: 3)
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
