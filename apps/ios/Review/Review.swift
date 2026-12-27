import XCTest

/// Touches the app and turns it sideways, so that someone without a Mac can look at what happens. review.sh runs it and keeps
/// the pictures. It is for looking, not a place to collect tests.
@MainActor final class Review: XCTestCase {
    private let app = XCUIApplication()

    override func setUp() async throws { continueAfterFailure = false }
    override func tearDown() async throws { if (testRun?.totalFailureCount ?? 0) > 0 { keep("stopped-here") } }

    /// What only a finger can show: a choice, a sheet with the screen behind it in use, a screen pushed inside a sheet, a tab.
    func testTouches() {
        XCUIDevice.shared.orientation = .portrait
        app.launchArguments = ["-screen", "tune"]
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

        tap("Practice piano")
        tap("Settings")
        let deeper = app.buttons["Advanced"].firstMatch
        XCTAssert(app.navigationBars["Settings"].waitForExistence(timeout: 10), "Settings didn't open")
        if !deeper.isHittable { app.swipeUp() } // it stands further down
        XCTAssert(deeper.waitForExistence(timeout: 10), "Settings has no training recordings")
        deeper.tap()
        XCTAssert(app.navigationBars["Advanced"].waitForExistence(timeout: 10), "Advanced wasn't pushed")
        keep("touch-pushed")
        app.navigationBars["Advanced"].buttons.firstMatch.tap()
        see("Settings")
        app.navigationBars["Settings"].buttons.firstMatch.tap() // to the piano's sheet, which it was opened from
        see("Pianos")
        app.buttons["Close"].firstMatch.tap()
        expect(deeper, "exists == false", "Settings didn't close")

        app.buttons["Check"].firstMatch.tap()
        XCTAssert(app.staticTexts["Strike both keys together"].waitForExistence(timeout: 10), "The Check tab didn't open")
        // A finger lands on the small keyboard, leaves it and slides on.
        let keys = app.descendants(matching: .any)["keyboard"].firstMatch
        keys.coordinate(withNormalizedOffset: CGVector(dx: 0.3, dy: 0.7)).press(forDuration: 0.1, thenDragTo: keys.coordinate(withNormalizedOffset: CGVector(dx: 0.999, dy: 3)))
        XCTAssert(app.staticTexts["C8"].waitForExistence(timeout: 5), "The key didn't go along with the finger")
        keep("touch-slid")
    }

    /// From the first screen to a client, a piano and its tuning, and back out to the visit.
    func testWorkingDay() {
        XCUIDevice.shared.orientation = .portrait
        app.launchArguments = []
        app.launch()
        let leave = app.buttons["Leave the tuning"].firstMatch
        if leave.waitForExistence(timeout: 20) { leave.tap() } // it opened where the last test was
        app.buttons["Clients"].firstMatch.tap()
        see("Clients")
        keep("day-1-clients")
        tap("Ruth Hale")
        see("Ruth Hale")
        keep("day-2-client")
        app.buttons["Add a piano"].firstMatch.tap()
        tap("Add piano")
        see("Ruth Hale's piano")
        keep("day-3-piano")
        tap("Start a visit without tuning")
        XCTAssert(app.buttons["Start tuning"].waitForExistence(timeout: 10), "The visit didn't open")
        keep("day-4-visit")
        app.navigationBars.buttons.firstMatch.tap()
        see("Ruth Hale's piano")
        tap("Start tuning")
        XCTAssert(leave.waitForExistence(timeout: 10), "The tuning didn't open")
        XCTAssert(app.buttons["Octave"].firstMatch.exists, "The tuning has other tabs")
        keep("day-5-tuning")
        leave.tap()
        XCTAssert(app.buttons["Earnings"].firstMatch.waitForExistence(timeout: 10), "Leaving the tuning didn't lead to the business")
        keep("day-6-left")
        app.buttons["Pianos"].firstMatch.tap()
        see("Pianos")
        keep("day-7-pianos")
    }

    /// The graphs of Tune under a finger: a tap makes one larger, two fingers bring it closer, one moves it, and a swipe turns the page.
    func testGraphs() {
        XCUIDevice.shared.orientation = .portrait
        app.launchArguments = ["-screen", "tune", "-act", "{\"do\":\"test.strike\"}\n{\"do\":\"tune.showGraph\",\"value\":\"curve\"}", "-every", "4"]
        app.launch()
        let whole = app.buttons["Show it whole"].firstMatch, larger = app.buttons["Make Curve larger"].firstMatch, smaller = app.buttons["Make Curve smaller"].firstMatch
        let curve = app.descendants(matching: .any)["tuneCurve"].firstMatch
        XCTAssert(larger.waitForExistence(timeout: 30), "Tune has no graphs")
        curve.tap()
        XCTAssert(smaller.waitForExistence(timeout: 10), "A tap didn't make the curve larger")
        curve.pinch(withScale: 2.5, velocity: 2.5)
        XCTAssert(whole.waitForExistence(timeout: 10), "Two fingers didn't bring the curve closer")
        keep("finger-1-closer")
        curve.swipeLeft()
        XCTAssert(smaller.exists && whole.exists, "A drag on a zoomed graph turned the page")
        keep("finger-2-moved")
        whole.tap()
        expect(whole, "exists == false", "The curve wasn't shown whole again")
        curve.coordinate(withNormalizedOffset: CGVector(dx: 0.15, dy: 0.15)).tap()
        XCTAssert(larger.waitForExistence(timeout: 10), "A tap didn't make the curve smaller")
        curve.swipeLeft()
        let next = app.buttons["Make Key larger"].firstMatch
        XCTAssert(next.waitForExistence(timeout: 10), "A swipe didn't turn the page")
        keep("finger-3-swiped")
    }

    /// An address that is suggested while it is typed, with the list of a small state from where the real app gets it.
    func testAddresses() {
        continueAfterFailure = true // a Mac is hard to come by, so look at all of it
        XCUIDevice.shared.orientation = .portrait
        app.launchArguments = ["-screen", "clients", "-act", "{\"do\":\"clients.new\"}"]
        app.launch()
        // Its name is what a finger finds: tapping it is tapping the field.
        let field = app.staticTexts["Address"].firstMatch
        XCTAssert(field.waitForExistence(timeout: 30), "The form of a new client didn't open")
        field.tap()
        app.typeText("12 ch")
        let offer = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Suggest addresses'")).firstMatch
        XCTAssert(offer.waitForExistence(timeout: 10), "Nothing leads to the lists")
        Thread.sleep(forTimeInterval: 1)
        keep("address-1-offer")
        XCTAssert(offer.isHittable, "The way to the lists is under the keyboard")
        offer.tap()
        let state = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Vermont'")).firstMatch
        XCTAssert(app.navigationBars["Address suggestions"].waitForExistence(timeout: 10), "The lists didn't open")
        keep("address-2-lists")
        for _ in 0..<12 where !state.isHittable { app.swipeUp() }
        state.tap()
        let came = XCTNSPredicateExpectation(predicate: NSPredicate(format: "isSelected == true"), object: state)
        XCTAssertEqual(XCTWaiter().wait(for: [came], timeout: 40), .completed, "The list didn't come")
        keep("address-3-list-kept")
        app.navigationBars["Address suggestions"].buttons.firstMatch.tap()
        XCTAssert(field.waitForExistence(timeout: 10), "The form didn't come back")
        field.tap()
        app.typeText("urch st, burl")
        let found = app.buttons.matching(NSPredicate(format: "label CONTAINS 'Burlington, VT'")).firstMatch
        XCTAssert(found.waitForExistence(timeout: 10), "Nothing was suggested")
        Thread.sleep(forTimeInterval: 1)
        keep("address-4-suggested")
        XCTAssert(found.isHittable, "The suggestion is under the keyboard")
        found.tap()
        expect(found, "exists == false", "The suggestions stayed")
        let taken = app.descendants(matching: .any).matching(NSPredicate(format: "value CONTAINS 'Burlington, VT 05401'")).firstMatch
        XCTAssert(taken.waitForExistence(timeout: 10), "The address wasn't taken")
        keep("address-5-picked")
    }

    /// A list of earlier work: pasted the way a person does it, looked at, added, and taken out again.
    func testPastWork() {
        continueAfterFailure = true
        XCUIDevice.shared.orientation = .portrait
        UIPasteboard.general.string = "Date,Customer,Charge,Notes\n2025-02-23,Ada Bell,75.00,Tuning\n2025-04-03,Ada Bell,95.00,Tuning\n2026-02-07,Ruth Hale,150.00,\"Tuning; A=435. Payment via Venmo\"\n2026-04-04,Eli Ford,0.00,Follow-up"
        app.launchArguments = ["-screen", "clients"]
        app.launch()
        XCTAssert(app.navigationBars["Clients"].waitForExistence(timeout: 30), "Clients didn't open")
        keep("past-1-clients")
        tap("Add past visits")
        let field = app.staticTexts["Your list"].firstMatch
        XCTAssert(field.waitForExistence(timeout: 10), "The list didn't open")
        keep("past-2-empty")
        field.tap()
        Thread.sleep(forTimeInterval: 1)
        // on the line under its name, where the words go
        field.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 2.2)).press(forDuration: 1.2)
        let paste = app.descendants(matching: .any).matching(NSPredicate(format: "label == 'Paste'")).firstMatch
        XCTAssert(paste.waitForExistence(timeout: 10), "There is no way to paste")
        keep("past-3-paste")
        paste.tap()
        XCTAssert(app.staticTexts["4 visits for 3 clients, $320.00 in all"].waitForExistence(timeout: 10), "The list wasn't read")
        Thread.sleep(forTimeInterval: 1)
        keep("past-4-found")
        tap("Add 4 visits")
        XCTAssert(app.staticTexts["4 visits are in the app now."].waitForExistence(timeout: 10), "They weren't added")
        keep("past-5-added")
        let before = app.buttons.matching(NSPredicate(format: "label CONTAINS '4 visits'")).firstMatch
        XCTAssert(before.waitForExistence(timeout: 10), "What was added isn't listed")
        for _ in 0..<4 where !before.isHittable { app.swipeUp() }
        before.tap()
        XCTAssert(app.alerts.firstMatch.waitForExistence(timeout: 10), "Nothing asks before the list goes")
        keep("past-6-ask")
        app.alerts.buttons["Take out"].tap()
        XCTAssert(app.staticTexts["It is all out again."].waitForExistence(timeout: 10), "It wasn't taken out")
        app.navigationBars.buttons["Close"].firstMatch.tap()
        see("Clients")
        XCTAssertFalse(app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Ada Bell'")).firstMatch.exists, "A client taken out is still there")
        keep("past-7-out")
    }

    /// A payment that was a mistake, found in the report: asked about first, over the sheet it is on.
    func testDeleting() {
        XCUIDevice.shared.orientation = .portrait
        app.launchArguments = ["-screen", "report", "-act", "{\"do\":\"report.setPeriod\",\"value\":\"all\"}"]
        app.launch()
        XCTAssert(app.navigationBars["Report"].waitForExistence(timeout: 30), "The report didn't open")
        let payments = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Ruth Hale'"))
        for _ in 0..<6 where !payments.firstMatch.isHittable { app.swipeUp() }
        keep("delete-1-report")
        let before = payments.count
        payments.firstMatch.tap()
        see("Payment")
        let delete = app.buttons["Delete this payment"].firstMatch
        for _ in 0..<4 where !delete.isHittable { app.swipeUp() }
        keep("delete-2-payment")
        delete.tap()
        let alert = app.alerts["Delete this payment?"]
        XCTAssert(alert.waitForExistence(timeout: 10), "Nothing asks before a payment goes")
        Thread.sleep(forTimeInterval: 1)
        keep("delete-3-ask")
        alert.buttons["Cancel"].tap()
        expect(alert, "exists == false", "Cancel didn't close the question")
        XCTAssert(delete.exists, "Cancel deleted the payment")
        delete.tap()
        XCTAssert(alert.waitForExistence(timeout: 10), "It asks only once")
        alert.buttons["Delete"].tap()
        XCTAssert(app.navigationBars["Report"].waitForExistence(timeout: 10), "The report didn't come back")
        Thread.sleep(forTimeInterval: 1)
        keep("delete-4-gone")
        XCTAssertEqual(payments.count, before - 1, "The payment is still there")
    }

    /// simctl can't turn a device, so these pictures are taken here.
    func testSideways() {
        XCUIDevice.shared.orientation = .landscapeLeft
        for (screen, strike) in [("tune", "test.strike"), ("sweep", ""), ("check", "check.strike"), ("octave", "octave.strike"), ("client", ""), ("today", ""), ("testPiano", "test.strike")] {
            app.launchArguments = ["-tab", "tune", "-screen", screen] + (strike.isEmpty ? [] : ["-act", "{\"do\":\"\(strike)\"}"])
            app.launch()
            XCTAssert(app.buttons.firstMatch.waitForExistence(timeout: 30), "The app didn't open")
            Thread.sleep(forTimeInterval: 3)
            keep("sideways-\(screen)")
        }
        XCUIDevice.shared.orientation = .portrait
    }

    private func see(_ title: String) { XCTAssert(app.navigationBars[title].waitForExistence(timeout: 10), "\(title) didn't open") }
    /// Touches a row, which may stand further down.
    private func tap(_ words: String) {
        let row = app.buttons.matching(NSPredicate(format: "label BEGINSWITH %@", words)).firstMatch
        XCTAssert(row.waitForExistence(timeout: 10), "\(words) isn't there")
        for _ in 0..<4 where !row.isHittable { app.swipeUp() }
        row.tap()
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
