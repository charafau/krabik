import XCTest

/// Drives the router example: pages, the sign-in guard, tabs and deep links.
final class RouterUITests: XCTestCase {
    private var app: XCUIApplication!

    override func setUpWithError() throws {
        continueAfterFailure = false
        app = XCUIApplication()
        app.launch()
        // The splash shows while the saved session loads.
        XCTAssertTrue(app.staticTexts["Groceries"].waitForExistence(timeout: 10))
    }

    override func tearDownWithError() throws {
        app = nil
    }

    func testPagesGuardsAndTabs() throws {
        app.staticTexts["Ideas"].tap()
        XCTAssertTrue(app.staticTexts["This page is at /notes/2."].waitForExistence(timeout: 5))

        // The editor needs a user: the login page shows instead.
        app.buttons["Edit"].tap()
        XCTAssertTrue(
            app.staticTexts["This page needs a signed-in user."].waitForExistence(timeout: 5)
        )

        // After signing in, the editor opens by itself.
        app.buttons["Sign in"].tap()
        XCTAssertTrue(app.buttons["Save"].waitForExistence(timeout: 5))

        // Each tab keeps its own pages.
        app.tabBars.buttons["Settings"].tap()
        XCTAssertTrue(app.staticTexts["Signed in as Ada"].waitForExistence(timeout: 5))
        app.tabBars.buttons["Notes"].tap()
        XCTAssertTrue(app.buttons["Save"].waitForExistence(timeout: 5))
    }

    func testALinkReachesTheRunningAppAndWaitsForTheSignIn() throws {
        XCUIDevice.shared.system.open(URL(string: "router-example://settings/account/profile")!)
        // The system asks before it opens an app for a link.
        let springboard = XCUIApplication(bundleIdentifier: "com.apple.springboard")
        let open = springboard.buttons["Open"]
        if open.waitForExistence(timeout: 5) {
            open.tap()
        }
        XCTAssertTrue(
            app.staticTexts["This page needs a signed-in user."].waitForExistence(timeout: 5)
        )
        app.buttons["Sign in"].tap()
        XCTAssertTrue(app.staticTexts["Ada"].waitForExistence(timeout: 5))

        let attachment = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        attachment.name = "profile-after-link"
        attachment.lifetime = .keepAlways
        add(attachment)
    }
}
