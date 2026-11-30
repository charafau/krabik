import XCTest

/// Drives the sign-up railway down each track.
final class SignupUITests: XCTestCase {
    private var app: XCUIApplication!

    override func setUpWithError() throws {
        continueAfterFailure = false
        app = XCUIApplication()
        app.launch()
        XCTAssertTrue(app.buttons["Create account"].waitForExistence(timeout: 10))
    }

    override func tearDownWithError() throws {
        app = nil
    }

    func testEveryFieldErrorShowsAtOnce() throws {
        app.buttons["Create account"].tap()
        XCTAssertTrue(app.staticTexts["Use 3 to 20 characters"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.staticTexts["Enter an address like ada@example.com"].exists)
        XCTAssertTrue(app.staticTexts["Use at least 8 characters"].exists)
    }

    func testAValidFormEndsOnTheSuccessTrack() throws {
        fillIn()
        app.buttons["Create account"].tap()
        XCTAssertTrue(app.staticTexts["Welcome, ada_l!"].waitForExistence(timeout: 5))
    }

    func testATakenNameEndsOnTheFailureTrack() throws {
        fillIn()
        app.switches["Name is taken"].tap()
        app.buttons["Create account"].tap()
        XCTAssertTrue(app.staticTexts["The name \"ada_l\" is taken"].waitForExistence(timeout: 5))
    }

    private func fillIn() {
        type("Ada_L", into: app.textFields["User name"])
        type("ada@example.com", into: app.textFields["E-mail"])
        type("lovelace1815", into: app.secureTextFields["Password"])
        // Closes the keyboard, which covers the switches.
        app.staticTexts["Create an account"].tap()
    }

    private func type(_ text: String, into field: XCUIElement) {
        XCTAssertTrue(field.waitForExistence(timeout: 5))
        field.tap()
        field.typeText(text)
    }
}
