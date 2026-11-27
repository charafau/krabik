package com.example.krabik_ui_dsl

import dev.krabik.ui.*
import dev.krabik.ui.testing.findFirst
import dev.krabik.ui.testing.findRustRoot
import android.content.pm.ActivityInfo
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.widget.ProgressBar
import androidx.lifecycle.Lifecycle
import androidx.test.core.app.ActivityScenario
import androidx.test.espresso.Espresso.onView
import androidx.test.espresso.action.GeneralLocation
import androidx.test.espresso.action.GeneralSwipeAction
import androidx.test.espresso.action.Press
import androidx.test.espresso.action.Swipe
import androidx.test.espresso.action.ViewActions.click
import androidx.test.espresso.action.ViewActions.swipeLeft
import androidx.test.espresso.action.ViewActions.swipeUp
import androidx.test.espresso.assertion.ViewAssertions.doesNotExist
import androidx.test.espresso.assertion.ViewAssertions.matches
import androidx.test.espresso.matcher.ViewMatchers.isDisplayed
import androidx.test.espresso.matcher.ViewMatchers.isEnabled
import androidx.test.espresso.matcher.ViewMatchers.isNotChecked
import androidx.test.espresso.matcher.ViewMatchers.isRoot
import androidx.test.espresso.matcher.ViewMatchers.isSelected
import androidx.test.espresso.matcher.ViewMatchers.withContentDescription
import androidx.test.espresso.matcher.ViewMatchers.withText
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.hamcrest.Matchers.anyOf
import org.hamcrest.Matchers.not
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** Drives one page per widget in the showcase. */
@RunWith(AndroidJUnit4::class)
class ShowcaseTest {

    @Test
    fun catalogsNewControls() {
        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            openPage("Radio group")
            onView(withText("Selected: Medium")).check(matches(isDisplayed()))
            onView(withText("Large")).perform(click())
            onView(withText("Selected: Large")).check(matches(isDisplayed()))
            tapBack()

            openPage("Slider")
            onView(withText("Volume: 40")).check(matches(isDisplayed()))
            onView(withContentDescription("Stepped volume")).perform(
                GeneralSwipeAction(
                    Swipe.FAST,
                    GeneralLocation.CENTER,
                    GeneralLocation.CENTER_RIGHT,
                    Press.FINGER,
                ),
            )
            onView(withText("Stepped: 100")).check(matches(isDisplayed()))
            tapBack()

            openPage("Date picker")
            onView(withText("Compact: 2026-11-12")).check(matches(isDisplayed()))
            onView(withText("2026-11-12")).perform(click())
            onView(withText("OK")).perform(click())
            onView(withText("Compact: 2026-11-12")).check(matches(isDisplayed()))
            onView(withContentDescription("Inline date"))
                .perform(androidx.test.espresso.action.ViewActions.scrollTo())
                .check(matches(isDisplayed()))
            onView(withText("Time: 10:30")).perform(
                androidx.test.espresso.action.ViewActions.scrollTo(),
            )
            onView(withText("10:30")).perform(click())
            onView(withText("OK")).perform(click())
            onView(withText("Time: 10:30")).check(matches(isDisplayed()))
            onView(isRoot()).perform(swipeUp())
            onView(withContentDescription("Date and time")).check(matches(isDisplayed()))
            onView(withContentDescription("Bounded date")).check(matches(isDisplayed()))
            onView(withText("Bounded: 2026-06-15")).check(matches(isDisplayed()))
            tapBack()

            openPage("Tabs")
            onView(withText("Overview: the first tab is selected by default."))
                .check(matches(isDisplayed()))
            onView(withText("Settings")).perform(click())
            onView(withText("Settings: tapping a tab sends the selected index."))
                .check(matches(isDisplayed()))
            tapBack()

            openPage("Frames & opacity")
            onView(withText("Panel is open.")).check(matches(isDisplayed()))
            onView(withText("Hide panel")).perform(click())
            onView(withText("Panel is closed.")).check(matches(isDisplayed()))
            onView(withText("Show panel")).perform(click())
            onView(withText("Panel is open.")).check(matches(isDisplayed()))
            tapBack()

            openPage("Decoration")
            onView(withText("Warm card")).check(matches(isDisplayed()))
            onView(withText("Cool palette")).perform(click())
            onView(withText("Cool card")).check(matches(isDisplayed()))
            tapBack()

            openPage("Enter & exit")
            onView(withText("2 cards")).check(matches(isDisplayed()))
            onView(withText("Add card")).perform(click())
            onView(withText("3 cards")).check(matches(isDisplayed()))
            onView(withText("Remove card")).perform(click())
            onView(withText("2 cards")).check(matches(isDisplayed()))
            tapBack()

            openPage("Curves & springs")
            onView(withText("Target: narrow")).check(matches(isDisplayed()))
            onView(withText("Run curves")).perform(click())
            onView(withText("Target: wide")).check(matches(isDisplayed()))
            tapBack()

            openPage("Progress")
            onView(withText("Set 100%")).perform(click())
            onView(withText("100%")).check(matches(isDisplayed()))
            tapBack()

            openPage("Spinner")
            onView(withContentDescription("Loading spinner")).check(matches(isDisplayed()))
            scenario.onActivity { activity ->
                val spinner = findProgressBar(activity.window.decorView)
                assertTrue("spinner is not indeterminate", spinner!!.isIndeterminate)
            }
            tapBack()

            openPage("Image")
            onView(withContentDescription("Krabik app icon")).check(matches(isDisplayed()))
            onView(withContentDescription("Intrinsic asset icon")).check(matches(isDisplayed()))
            tapBack()

            openPage("Recycled list")
            onView(withText("Row taps: 0")).check(matches(isDisplayed()))
            onView(withContentDescription("Tap Recycled row 1")).perform(click())
            onView(withText("Row taps: 1")).check(matches(isDisplayed()))
            onView(withContentDescription("Shuffle rows")).perform(click())
            onView(withText("Recycled row 1 · updated")).check(matches(isDisplayed()))
            tapBack()

            openPage("Styling")
            onView(withText("Disabled action")).check(matches(not(isEnabled())))
            tapBack()
        }
    }

    /** The native chrome a Scaffold adds around a screen's content. */
    @Test
    fun scaffoldFloatingButtonSnackbarAndDrawer() {
        ActivityScenario.launch(MainActivity::class.java).use {
            openPage("Scaffold")
            onView(withText("Items: 0")).check(matches(isDisplayed()))

            // The floating action button adds an item and raises a snackbar,
            // whose action takes the item back.
            onView(withText("Add")).perform(click())
            awaitText("Items: 1")
            awaitText("Added item 1")
            onView(withText("Undo")).perform(click())
            awaitText("Items: 0")
            awaitNoText("Added item 1")

            // The drawer opens from state and a destination closes it again.
            onView(withText("Open drawer")).perform(click())
            awaitText("Archive")
            onView(withText("Archive")).perform(click())
            awaitText("Section: Archive")
            Thread.sleep(600)
            onView(withText("Archive")).check(matches(not(isDisplayed())))

            // The system back action closes an open drawer before anything else.
            onView(withText("Open drawer")).perform(click())
            awaitText("Settings")
            androidx.test.espresso.Espresso.pressBack()
            Thread.sleep(600)
            onView(withText("Settings")).check(matches(not(isDisplayed())))
            onView(withText("Section: Archive")).check(matches(isDisplayed()))

            // Leaving the screen takes its chrome with it.
            tapBack()
            onView(withText("Krabik UI DSL")).check(matches(isDisplayed()))
            onView(withText("Add")).check(doesNotExist())
        }
    }

    /**
     * The manifest handles rotation itself, so the activity, the Rust session
     * and the native views all survive it; only the layout changes.
     */
    @Test
    fun rotationKeepsTheActivityTheStackAndTheState() {
        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            openPage("Radio group")
            onView(withText("Large")).perform(click())
            onView(withText("Selected: Large")).check(matches(isDisplayed()))

            var portrait: MainActivity? = null
            var portraitWidth = 0
            scenario.onActivity { activity ->
                portrait = activity
                portraitWidth = findRustRoot(activity.window.decorView)!!.width
                activity.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_LANDSCAPE
            }
            Thread.sleep(2000)

            try {
                scenario.onActivity { activity ->
                    assertTrue("rotation must not recreate the activity", activity === portrait)
                    assertTrue(
                        "the device is in landscape",
                        activity.resources.configuration.orientation ==
                            Configuration.ORIENTATION_LANDSCAPE,
                    )
                    val root = findRustRoot(activity.window.decorView)!!
                    assertTrue("Rust laid the screen out for the new width", root.width > portraitWidth)
                }
                // Same screen, same choice.
                onView(withText("Selected: Large")).check(matches(isDisplayed()))
            } finally {
                scenario.onActivity { activity ->
                    activity.requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_PORTRAIT
                }
                Thread.sleep(2000)
            }

            // The stack is intact: back returns to the catalog.
            onView(withText("Selected: Large")).check(matches(isDisplayed()))
            tapBack()
            onView(withText("Krabik UI DSL")).check(matches(isDisplayed()))
        }
    }

    /**
     * Slow work runs off the main thread: the screen stays usable while it
     * runs, and the result arrives as a message.
     */
    @Test
    fun backgroundWorkReportsBackWithoutBlockingTheScreen() {
        ActivityScenario.launch(MainActivity::class.java).use {
            openPage("Async")
            onView(withText("Nothing loaded yet")).check(matches(isDisplayed()))

            onView(withText("Load")).perform(click())
            onView(withText("Loading…")).check(matches(isDisplayed()))
            // The request takes a couple of seconds; taps are handled meanwhile.
            onView(withText("Tap")).perform(click())
            onView(withText("Taps: 1")).check(matches(isDisplayed()))
            onView(withText("Loading…")).check(matches(isDisplayed()))

            awaitText("Loaded 3 items")
        }
    }

    /**
     * Work started before the activity is recreated delivers its result to
     * the activity that replaces it.
     */
    @Test
    fun backgroundWorkSurvivesRecreation() {
        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            openPage("Async")
            onView(withText("Load")).perform(click())
            onView(withText("Loading…")).check(matches(isDisplayed()))

            scenario.recreate()

            // Same screen, and the request that was running still reports.
            awaitText("Loaded 3 items")
        }
    }

    /** A timer runs while the application asks for it and the app is in front. */
    @Test
    fun aSubscriptionTicksOnlyWhileItIsWanted() {
        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            openPage("Async")
            onView(withText("Ticks: 0")).check(matches(isDisplayed()))

            onView(withContentDescription("Clock")).perform(click())
            awaitText("Ticks: 2")

            // In the background the clock stands still.
            scenario.moveToState(Lifecycle.State.CREATED)
            Thread.sleep(3500)
            scenario.moveToState(Lifecycle.State.RESUMED)
            val resumed = ticks()
            assertTrue("the clock ran in the background: $resumed", resumed <= 4)

            // Switched off, it stops. Right after the activity returns to the
            // front a tap can still go to the window that covered it, so the
            // tap is repeated until the switch has taken it.
            for (attempt in 1..5) {
                onView(withContentDescription("Clock")).perform(click())
                Thread.sleep(400)
                val off = try {
                    onView(withContentDescription("Clock")).check(matches(isNotChecked()))
                    true
                } catch (_: Throwable) {
                    false
                }
                if (off) break
            }
            onView(withContentDescription("Clock")).check(matches(isNotChecked()))
            Thread.sleep(500)
            val stopped = ticks()
            Thread.sleep(2500)
            val later = ticks()
            assertTrue(
                "the clock kept running after it was switched off: $stopped then $later",
                later == stopped,
            )
        }
    }

    /** The number the Async page shows after "Ticks: ". */
    private fun ticks(): Int {
        for (count in 0..60) {
            if (isVisible("Ticks: $count")) return count
        }
        throw AssertionError("no tick count on screen")
    }

    /**
     * A switch between light and dark recreates the activity, so the native
     * chrome picks up the new theme. The application and its screens must
     * come back as they were, repainted for the new appearance.
     */
    @Test
    fun switchingToDarkKeepsTheScreenAndItsState() {
        val automation = InstrumentationRegistry.getInstrumentation().uiAutomation
        fun night(mode: String) {
            automation.executeShellCommand("cmd uimode night $mode").close()
            Thread.sleep(2500)
        }
        fun screenBackground(scenario: ActivityScenario<MainActivity>): Int {
            var color = 0
            scenario.onActivity { activity ->
                val screen = activity.supportFragmentManager.fragments
                    .last { it.view != null && it is KrabikScreenFragment }
                color = (screen.requireView().background as ColorDrawable).color
            }
            return color
        }

        night("no")
        try {
            ActivityScenario.launch(MainActivity::class.java).use { scenario ->
                openPage("Radio group")
                onView(withText("Large")).perform(click())
                onView(withText("Selected: Large")).check(matches(isDisplayed()))
                assertTrue(Color.luminance(screenBackground(scenario)) > 0.5f)

                night("yes")

                // Still on the page, with the choice made before the switch.
                onView(withText("Selected: Large")).check(matches(isDisplayed()))
                assertTrue(
                    "the screen must be repainted dark",
                    Color.luminance(screenBackground(scenario)) < 0.5f,
                )
                // The stack came back too: back returns to the catalog.
                tapBack()
                onView(withText("Krabik UI DSL")).check(matches(isDisplayed()))
            }
        } finally {
            night("no")
        }
    }

    @Test
    fun navigationScreensPaintAnOpaqueBackground() {
        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            openPage("Text")
            scenario.onActivity { activity ->
                val screen = activity.supportFragmentManager.fragments
                    .last { it.view != null && it is KrabikScreenFragment }
                val background = screen.requireView().background as? ColorDrawable
                assertTrue(
                    "navigation screens must be opaque",
                    background != null && Color.alpha(background.color) == 255,
                )
            }
            tapBack()
        }
    }

    @Test
    fun nativeScreensAndPresentations() {
        ActivityScenario.launch(MainActivity::class.java).use {
            openPage("Text")
            onView(withText("Display 34 / bold")).check(matches(isDisplayed()))
            tapBack()
            onView(withText("Krabik UI DSL")).check(matches(isDisplayed()))

            openPage("Dialog")
            awaitText("Delete task?")
            onView(withText("Cancel")).perform(click())
            awaitNoText("Delete task?")

            // The system alert's other button and the back button close it too.
            openPage("Dialog")
            onView(withText("Delete")).perform(click())
            awaitNoText("Delete task?")
            openPage("Dialog")
            androidx.test.espresso.Espresso.pressBack()
            awaitNoText("Delete task?")

            openPage("Bottom sheet")
            onView(withText("Open bottom sheet")).check(matches(isDisplayed()))
            openSheet()
            onView(withText("Close")).perform(click())
            awaitNoText("Filters")

            // A native dismissal reaches Rust, so the sheet can be reopened.
            openSheet()
            androidx.test.espresso.Espresso.pressBack()
            awaitNoText("Filters")
            openSheet()
            onView(withText("Close")).perform(click())
            onView(withText("Open bottom sheet")).check(matches(isDisplayed()))
            tapBack()
        }
    }

    /**
     * An alert has three button slots. With more choices than that, all of
     * them are offered as a list, and a sheet whose content grows shows
     * the new rows.
     */
    @Test
    fun manyChoicesAndAGrowingSheet() {
        ActivityScenario.launch(MainActivity::class.java).use {
            openPage("Bottom sheet")
            onView(withText("Label: none")).check(matches(isDisplayed()))

            onView(withText("Choose a label")).perform(click())
            awaitText("Every choice is offered, in this order.")
            for (choice in listOf("Red", "Green", "Blue", "Yellow", "Cancel")) {
                onView(withText(choice)).check(matches(isDisplayed()))
            }
            onView(withText("Blue")).perform(click())
            awaitNoText("Every choice is offered, in this order.")
            awaitText("Label: Blue")

            openSheet()
            onView(withText("More filters")).perform(click())
            awaitText("From this week")
            onView(withText("Fewer filters")).check(matches(isDisplayed()))
            onView(withText("Close")).check(matches(isDisplayed())).perform(click())
            awaitNoText("Filters")
            tapBack()
        }
    }

    @Test
    fun poppingKeepsThePreviousScreenAlive() {
        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            var home: android.view.View? = null
            scenario.onActivity { activity ->
                home = activity.supportFragmentManager.fragments
                    .first { it is KrabikScreenFragment }.view
            }
            openPage("Text")
            androidx.test.espresso.Espresso.pressBack()
            Thread.sleep(500)
            scenario.onActivity { activity ->
                val screens = activity.supportFragmentManager.fragments
                    .filterIsInstance<KrabikScreenFragment>()
                assertTrue("only the home screen remains", screens.size == 1)
                assertTrue("the home view was not rebuilt", screens[0].view === home)
            }
        }
    }

    @Test
    fun containersDemo() {
        ActivityScenario.launch(MainActivity::class.java).use {
            openPage("View pager")
            onView(withText("Page 1 of 3")).check(matches(isDisplayed()))
            onView(withContentDescription("View pager")).perform(swipeLeft())
            Thread.sleep(700)
            onView(anyOf(withText("Page 2 of 3"), withText("Page 3 of 3")))
                .check(matches(isDisplayed()))
            tapBack()

            openPage("Tabs view")
            onView(withText("Selected: Overview")).check(matches(isDisplayed()))
            onView(withText("Details")).perform(click())
            Thread.sleep(500)
            onView(withText("Selected: Details")).check(matches(isDisplayed()))
            onView(withText("Details page content.")).check(matches(isDisplayed()))

            // Swiping the pager moves the tab highlight: the tab bar is
            // updated in place from the application's new selection.
            onView(withText("Details page content.")).perform(swipeLeft())
            Thread.sleep(700)
            onView(withText("Selected: Settings")).check(matches(isDisplayed()))
            onView(withText("Settings")).check(matches(isSelected()))
            onView(withText("Details")).check(matches(not(isSelected())))
            tapBack()

            openPage("Bottom navigation")
            onView(withText("Home destination")).check(matches(isDisplayed()))
            onView(withContentDescription("Search")).perform(click())
            onView(withText("Search destination")).check(matches(isDisplayed()))
            tapBack()

            openPage("Toolbar")
            onView(withText("Toolbar taps: 0")).check(matches(isDisplayed()))
            onView(withText("Refresh")).perform(click())
            onView(withText("Toolbar taps: 1")).check(matches(isDisplayed()))
            onView(withText("Save")).perform(click())
            onView(withText("Toolbar taps: 2")).check(matches(isDisplayed()))
            // The lines of the "more" menu are behind the toolbar's three dots.
            onView(withContentDescription("More options")).perform(click())
            onView(withText("Settings"))
                .inRoot(androidx.test.espresso.matcher.RootMatchers.isPlatformPopup())
                .perform(click())
            awaitText("Toolbar taps: 3")
            awaitText("Last action: Settings")
            tapBack()
        }
    }

    /** Swiping a row of a recycled list away, and a row the application keeps. */
    @Test
    fun listRowsCanBeSwipedAway() {
        ActivityScenario.launch(MainActivity::class.java).use {
            openPage("List gestures")
            awaitText("32 rows · Fruit 1, Fruit 2, Fruit 3")
            onView(withText("Fruit 2")).perform(swipeLeft())
            awaitText("31 rows · Fruit 1, Fruit 3, Fruit 4")
            awaitNoText("Fruit 2")
            // The application keeps a header: the row comes back.
            onView(withText("Fruit")).perform(swipeLeft())
            Thread.sleep(800)
            awaitText("31 rows · Fruit 1, Fruit 3, Fruit 4")
            awaitText("Fruit")
            onView(withText("Reset")).perform(click())
            awaitText("32 rows · Fruit 1, Fruit 2, Fruit 3")
            awaitText("Fruit 2")
            tapBack()
        }
    }

    /** Plugin views: a star rating and a web view. */
    @Test
    fun nativeViewsAreLaidOutAndReportBack() {
        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            openPage("Plugins")
            awaitText("Stars: 2")
            fun rating(): android.widget.RatingBar {
                var found: android.widget.RatingBar? = null
                scenario.onActivity { activity ->
                    found = findRustRoot(activity.window.decorView)?.findFirst<android.widget.RatingBar>()
                }
                return found ?: throw AssertionError("no rating bar")
            }
            // The view shows the property it was told, at the size Rust gave it.
            val bar = rating()
            assertTrue(bar.rating == 2f)
            val host = bar.parent as android.view.View
            val density = bar.resources.displayMetrics.density
            assertTrue(kotlin.math.abs(host.width / density - 240f) < 1f)
            assertTrue(kotlin.math.abs(host.height / density - 56f) < 1f)

            // A new property reaches the same view.
            onView(withText("One star")).perform(click())
            awaitText("Stars: 1")
            assertTrue(rating() === bar && bar.rating == 1f)

            // What the view reports reaches the application.
            scenario.onActivity { bar.rating = 4f }
            onView(org.hamcrest.Matchers.instanceOf(android.widget.RatingBar::class.java))
                .perform(click())
            awaitText("Stars: 3")

            // The web view plugin loaded its page and said so. The counter is
            // under the web view, below the first screen.
            swipeTo("Local page")
            awaitText("Pages loaded: 1", 15000)
            // The view nothing is registered under is at the end of the page.
            repeat(3) { onView(isRoot()).perform(swipeUp()) }
            Thread.sleep(500)
            onView(withContentDescription("Missing view")).check(matches(isDisplayed()))
            tapBack()
        }
    }

    /**
     * A plugin without a view: each call reaches the plugin's Kotlin through
     * its generated bridge, and the answer comes back to Rust as a message.
     */
    @Test
    fun permissionsPluginAnswersThroughItsChannel() {
        ActivityScenario.launch(MainActivity::class.java).use {
            openPage("Plugins")
            // The section is at the end of the page.
            repeat(3) { onView(isRoot()).perform(swipeUp()) }
            Thread.sleep(500)
            fun tap(label: String) = onView(withText(label)).perform(click())
            // The answer arrives as a message; the status line shows it.
            fun answer(text: String) = awaitText(text)
            answer("Permission: not asked yet")

            // A fresh install has not been given the camera.
            tap("Camera status")
            answer("Permission: Camera Denied")

            // Once it is granted, asking answers at once, without a prompt.
            val instrumentation = androidx.test.platform.app.InstrumentationRegistry.getInstrumentation()
            instrumentation.uiAutomation.grantRuntimePermission(
                instrumentation.targetContext.packageName,
                android.Manifest.permission.CAMERA,
            )
            tap("Ask for the camera")
            answer("Permission: Camera Granted")

            // The example does not declare the microphone, so it is not asked for.
            tap("Ask for the microphone")
            answer("Permission: Microphone NotDeclared")
            tapBack()
        }
    }

    /** The platform's popup menu on buttons and containers, and the choices built on it. */
    @Test
    fun menusAndChoicesWork() {
        ActivityScenario.launch(MainActivity::class.java).use {
            val popup = androidx.test.espresso.matcher.RootMatchers.isPlatformPopup()
            fun pick(line: String) {
                Thread.sleep(300)
                onView(withText(line)).inRoot(popup).perform(click())
            }

            openPage("Menus & choices")
            awaitText("Sorted by Name")
            onView(withContentDescription("Sort menu")).perform(click())
            pick("Date")
            awaitText("Sorted by Date")
            // The button shows what the application now says.
            awaitText("Sort: Date")

            onView(withContentDescription("More actions")).perform(click())
            pick("Delete")
            awaitText("Last action: Delete")

            // A context menu opens on a long press and leaves the tap alone.
            onView(withContentDescription("Context target")).perform(click())
            awaitText("Last action: Opened")
            onView(withContentDescription("Context target"))
                .perform(androidx.test.espresso.action.ViewActions.longClick())
            pick("Rename")
            awaitText("Last action: Rename")

            awaitText("Country: none")
            onView(withContentDescription("Country dropdown")).perform(click())
            pick("Japan")
            awaitText("Country: Japan")
            awaitText("Japan")
            // The menu marks the current option.
            onView(withContentDescription("Country dropdown")).perform(click())
            Thread.sleep(300)
            onView(withText("Japan")).inRoot(popup).check(matches(isDisplayed()))
            androidx.test.espresso.Espresso.pressBack()

            // A tap on the track moves the nearer thumb, to a multiple of ten.
            swipeTo("Price: 20 to 80")
            fun tapTrackAt(fraction: Float) = androidx.test.espresso.action.GeneralClickAction(
                androidx.test.espresso.action.Tap.SINGLE,
                { view ->
                    val at = IntArray(2)
                    view.getLocationOnScreen(at)
                    floatArrayOf(at[0] + view.width * fraction, at[1] + view.height / 2f)
                },
                Press.FINGER,
                0,
                0,
            )
            onView(withContentDescription("Price range")).perform(tapTrackAt(0.33f))
            awaitText("Price: 30 to 80")
            onView(withContentDescription("Price range")).perform(tapTrackAt(0.97f))
            awaitText("Price: 30 to 100")

            swipeTo("Range: Day")
            onView(withContentDescription("Copyable text"))
                .check { view, _ -> assertTrue((view as android.widget.TextView).isTextSelectable) }
            onView(withContentDescription("Week")).perform(click())
            awaitText("Range: Week")
            // Tapping the picked segment again changes nothing.
            onView(withContentDescription("Week")).perform(click())
            awaitText("Range: Week")
            tapBack()
        }
    }

    @Test
    fun pageTransitionsDemo() {
        ActivityScenario.launch(MainActivity::class.java).use {
            openPage("Page transitions")

            onView(withText("Push with slide")).perform(click())
            onView(withText("Pushed with the native slide transition."))
                .check(matches(isDisplayed()))
            tapBack()

            onView(withText("Push with fade")).perform(click())
            onView(withText("Pushed with a cross-fade transition."))
                .check(matches(isDisplayed()))
            tapBack()

            onView(withText("Push with no animation")).perform(click())
            onView(withText("Pushed with no animation."))
                .check(matches(isDisplayed()))
            tapBack()
            tapBack()
        }
    }

    /** The device's language and appearance reach the application. */
    @Test
    fun theApplicationHearsAboutTheEnvironment() {
        val automation = InstrumentationRegistry.getInstrumentation().uiAutomation
        fun night(mode: String) {
            automation.executeShellCommand("cmd uimode night $mode").close()
            Thread.sleep(2500)
        }
        val language = java.util.Locale.getDefault().language

        night("no")
        try {
            ActivityScenario.launch(MainActivity::class.java).use {
                openPage("Environment")
                onView(withText("Language: $language")).check(matches(isDisplayed()))
                onView(withText("Appearance: light")).check(matches(isDisplayed()))

                // The switch recreates the activity; the application it
                // kept is told what changed.
                night("yes")
                onView(withText("Appearance: dark")).check(matches(isDisplayed()))
                onView(withText("Language: $language")).check(matches(isDisplayed()))
            }
        } finally {
            night("no")
        }
    }

    /**
     * The application shows dark while the device is light. The activity is
     * recreated for it, as for a change on the device, and comes back on the
     * same page with the toolbar, the system bars and the colours Rust
     * paints all dark.
     */
    @Test
    fun theApplicationChoosesItsAppearance() {
        fun screenBackground(scenario: ActivityScenario<MainActivity>): Int {
            var color = 0
            scenario.onActivity { activity ->
                val screen = activity.supportFragmentManager.fragments
                    .last { it.view != null && it is KrabikScreenFragment }
                color = (screen.requireView().background as ColorDrawable).color
            }
            return color
        }
        fun nightResources(scenario: ActivityScenario<MainActivity>): Boolean {
            var night = false
            scenario.onActivity { activity ->
                night = activity.resources.configuration.uiMode and
                    Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
            }
            return night
        }

        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            try {
                openPage("Environment")
                onView(withText("Appearance: light")).check(matches(isDisplayed()))

                onView(withText("Always dark")).perform(click())
                awaitText("Appearance: dark")
                assertTrue("the theme is dark", nightResources(scenario))
                assertTrue(
                    "the screen is painted dark",
                    Color.luminance(screenBackground(scenario)) < 0.5f,
                )

                onView(withText("Always light")).perform(click())
                awaitText("Appearance: light")
                assertTrue("the theme is light", !nightResources(scenario))

                onView(withText("Follow device")).perform(click())
                Thread.sleep(1000)
                onView(withText("Appearance: light")).check(matches(isDisplayed()))
            } finally {
                // The choice belongs to the process; do not leak it into
                // the tests that follow.
                scenario.onActivity {
                    androidx.appcompat.app.AppCompatDelegate.setDefaultNightMode(
                        androidx.appcompat.app.AppCompatDelegate.MODE_NIGHT_FOLLOW_SYSTEM,
                    )
                }
            }
        }
    }

    /** The platform's pull-to-refresh on a scroll view and on a recycled list. */
    @Test
    fun pullingDownRefreshes() {
        // A drag from the middle of the view to well below it: far enough
        // for the refresh layout, wherever the view sits on the screen.
        val pullDown = GeneralSwipeAction(
            Swipe.SLOW,
            GeneralLocation.CENTER,
            { view ->
                val origin = IntArray(2).also(view::getLocationOnScreen)
                val density = view.resources.displayMetrics.density
                floatArrayOf(
                    origin[0] + view.width / 2f,
                    origin[1] + view.height / 2f + 320 * density,
                )
            },
            Press.FINGER,
        )
        ActivityScenario.launch(MainActivity::class.java).use {
            openPage("Pull to refresh")
            onView(withText("Scroll refreshes: 0")).check(matches(isDisplayed()))
            onView(withText("List refreshes: 0")).check(matches(isDisplayed()))

            onView(withText("Pull this box down")).perform(pullDown)
            awaitText("Scroll refreshes: 1")
            onView(withText("List refreshes: 0")).check(matches(isDisplayed()))

            // The list grows by a page of rows with every refresh.
            onView(withText("Message 6")).check(doesNotExist())
            onView(withText("Message 2")).perform(pullDown)
            awaitText("List refreshes: 1")
            onView(withText("Message 6")).check(matches(isDisplayed()))
        }
    }

    /**
     * An SVG asset is drawn by Rust at the size of its view, and a stack
     * puts its children on top of each other.
     */
    @Test
    fun aStackLayersItsChildrenOverVectorArt() {
        fun image(scenario: ActivityScenario<MainActivity>, label: String): android.widget.ImageView {
            var found: android.widget.ImageView? = null
            scenario.onActivity { activity ->
                found = findRustRoot(activity.window.decorView)
                    ?.findFirst<android.widget.ImageView> { it.contentDescription == label }
            }
            return found ?: throw AssertionError("no image labelled $label")
        }
        /** Waits for the background rendering and returns it. */
        fun rendering(view: android.widget.ImageView): android.graphics.Bitmap {
            repeat(50) {
                (view.drawable as? android.graphics.drawable.BitmapDrawable)?.bitmap?.let { return it }
                Thread.sleep(100)
            }
            throw AssertionError("the SVG was not rendered")
        }

        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            openPage("Stack")
            onView(withText("Caption over the art")).check(matches(isDisplayed()))
            onView(withText("Centered")).check(matches(isDisplayed()))

            val backdrop = image(scenario, "Sunrise backdrop")
            val bitmap = rendering(backdrop)
            // Drawn for the view, pixel for pixel, not scaled from a fixed size.
            assertTrue(bitmap.width == backdrop.width && bitmap.height == backdrop.height)
            // The top of the drawing is its dark blue sky.
            val sky = bitmap.getPixel(bitmap.width / 2, 4)
            assertTrue("the sky is blue", Color.blue(sky) > Color.red(sky))

            // The caption is inside the image's frame: it lies on top of it.
            var inside = false
            scenario.onActivity { activity ->
                val caption = findRustRoot(activity.window.decorView)!!
                    .findFirst<android.widget.TextView> { it.text.toString() == "Caption over the art" }!!
                val art = IntArray(2).also(backdrop::getLocationOnScreen)
                val text = IntArray(2).also(caption::getLocationOnScreen)
                inside = text[0] >= art[0] && text[1] >= art[1] &&
                    text[1] + caption.height <= art[1] + backdrop.height
            }
            assertTrue("the caption lies over the image", inside)
            tapBack()

            // On the Image page the view takes the drawing's 16:9 shape.
            openPage("Image")
            swipeTo("An SVG asset, drawn in Rust at the size it is shown. The sun's glow is an SVG blur filter.")
            val sunrise = image(scenario, "Vector sunrise")
            rendering(sunrise)
            assertTrue(
                "320x180 keeps its aspect ratio",
                kotlin.math.abs(sunrise.width * 9 - sunrise.height * 16) <= 16,
            )
        }
    }

    /**
     * Every `ImageScale`: on an SVG, Rust places the drawing in the pixels it
     * renders; on a bitmap, the image view gets the matching `ScaleType`.
     */
    @Test
    fun everyImageScalePlacesThePicture() {
        fun image(scenario: ActivityScenario<MainActivity>, label: String): android.widget.ImageView {
            var found: android.widget.ImageView? = null
            scenario.onActivity { activity ->
                found = findRustRoot(activity.window.decorView)
                    ?.findFirst<android.widget.ImageView> { it.contentDescription == label }
            }
            return found ?: throw AssertionError("no image labelled $label")
        }
        fun rendering(view: android.widget.ImageView): android.graphics.Bitmap {
            repeat(50) {
                (view.drawable as? android.graphics.drawable.BitmapDrawable)?.bitmap?.let { return it }
                Thread.sleep(100)
            }
            throw AssertionError("the SVG was not rendered")
        }

        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            openPage("Image")
            swipeTo("A picture smaller than the frame")
            // The 64x40 ticket in a 140x84 frame. A tenth of the way in from
            // the left, halfway down, is covered unless the ticket keeps its
            // natural size.
            for ((mode, covered) in listOf(
                "Fit" to true, "Fill" to true, "Stretch" to true,
                "Center" to false, "ScaleDown" to false,
            )) {
                val bitmap = rendering(image(scenario, "Small $mode"))
                val alpha = Color.alpha(bitmap.getPixel(bitmap.width / 10, bitmap.height / 2))
                assertTrue("$mode covers the left of the frame: $covered", (alpha > 200) == covered)
            }

            swipeTo("A bitmap")
            val types = mapOf(
                "Fit" to android.widget.ImageView.ScaleType.FIT_CENTER,
                "Fill" to android.widget.ImageView.ScaleType.CENTER_CROP,
                "Stretch" to android.widget.ImageView.ScaleType.FIT_XY,
                "Center" to android.widget.ImageView.ScaleType.CENTER,
                "ScaleDown" to android.widget.ImageView.ScaleType.CENTER_INSIDE,
            )
            for ((mode, type) in types) {
                assertTrue("Bitmap $mode is $type", image(scenario, "Bitmap $mode").scaleType == type)
            }

            // A remote image is placed by the image view too.
            swipeTo("A remote image")
            for ((mode, type) in types) {
                assertTrue("Remote $mode is $type", image(scenario, "Remote $mode").scaleType == type)
            }

            // With one side set, the other follows the 320x180 sunrise.
            swipeTo("Square frame: Fit letterboxes")
            fun size(label: String): Pair<Float, Float> {
                val view = image(scenario, label)
                val density = view.resources.displayMetrics.density
                return view.width / density to view.height / density
            }
            fun near(actual: Float, expected: Float) = kotlin.math.abs(actual - expected) < 1f
            val (widthW, widthH) = size("Sized width")
            assertTrue("width only: ${widthW}x$widthH", near(widthW, 120f) && near(widthH, 67.5f))
            val (heightW, heightH) = size("Sized height")
            assertTrue("height only: ${heightW}x$heightH", near(heightW, 85.3f) && near(heightH, 48f))
            val (squareW, squareH) = size("Sized square")
            assertTrue("square: ${squareW}x$squareH", near(squareW, 84f) && near(squareH, 84f))
            val (naturalW, naturalH) = size("Sized natural")
            assertTrue("natural: ${naturalW}x$naturalH", near(naturalW, 64f) && near(naturalH, 40f))
        }
    }

    @Test
    fun aContainerReactsToTaps() {
        ActivityScenario.launch(MainActivity::class.java).use {
            openPage("Container")
            onView(withText("Nothing tapped yet.")).check(matches(isDisplayed()))

            // A tap on the card's text lands on the card.
            onView(withText("Inbox")).perform(click())
            onView(withText("Last tapped: Inbox (1 taps)")).check(matches(isDisplayed()))

            // The button inside the card keeps its own tap.
            onView(withText("Mute")).perform(click())
            onView(withText("Unmute")).check(matches(isDisplayed()))
            onView(withText("Last tapped: Inbox (1 taps)")).check(matches(isDisplayed()))

            // A container that paints nothing is tappable too.
            onView(withContentDescription("Archive row")).perform(click())
            onView(withText("Last tapped: Archive (2 taps)")).check(matches(isDisplayed()))

            // Disabled and plain containers ignore taps.
            onView(withText("Disabled card")).perform(click())
            onView(withText("A plain container ignores taps.")).perform(click())
            onView(withText("Last tapped: Archive (2 taps)")).check(matches(isDisplayed()))
        }
    }

    @Test
    fun systemBackReturnsToTheCatalog() {
        ActivityScenario.launch(MainActivity::class.java).use {
            openPage("Spinner")
            androidx.test.espresso.Espresso.pressBack()
            Thread.sleep(400)
            // The catalog is revealed where the user left it, not rebuilt.
            onView(withText("Spinner")).check(matches(isDisplayed()))
        }
    }

    @Test
    fun windowedListMaterializesRows() {
        ActivityScenario.launch(MainActivity::class.java).use {
            openPage("Windowed list")
            onView(withText("Windowed row 1")).check(matches(isDisplayed()))
            // The 200-row list only materializes the visible window, so a row
            // outside it must not exist in the native hierarchy.
            onView(withText("Windowed row 200")).check(doesNotExist())
            tapBack()
        }
    }

    private fun findProgressBar(view: android.view.View): ProgressBar? {
        if (view is ProgressBar) return view
        if (view is android.view.ViewGroup) {
            for (index in 0 until view.childCount) {
                findProgressBar(view.getChildAt(index))?.let { return it }
            }
        }
        return null
    }

    /**
     * Opens the bottom sheet and waits for it.
     *
     * A sheet that was just dismissed keeps its window on screen while it
     * animates out, and a tap during that time lands on its scrim instead of
     * the button underneath. Tap again once the window is gone.
     */
    private fun openSheet() {
        repeat(4) {
            onView(withText("Open bottom sheet")).perform(click())
            try {
                awaitText("Filters", timeoutMs = 1500)
                return
            } catch (_: Throwable) {
                // The previous sheet's window swallowed the tap.
            }
        }
        awaitText("Filters")
    }

    /**
     * Weights, italics, decorations, letter spacing and line heights reach the
     * native text views, and a text's frame is the size its style needs.
     */
    @Test
    fun textStylesAreMeasuredForWhatIsDrawn() {
        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            openPage("Text")
            awaitText("Thin 100")

            fun text(content: String): android.widget.TextView {
                var found: android.widget.TextView? = null
                scenario.onActivity { activity ->
                    found = findRustRoot(activity.window.decorView)
                        ?.findFirst<android.widget.TextView> { it.text.toString() == content }
                }
                return found ?: throw AssertionError("no text \"$content\"")
            }
            fun dp(view: android.view.View, pixels: Int): Float =
                pixels / view.resources.displayMetrics.density

            if (android.os.Build.VERSION.SDK_INT >= android.os.Build.VERSION_CODES.P) {
                assertTrue(text("Thin 100").typeface.weight == 100)
                assertTrue(text("Medium 500").typeface.weight == 500)
                assertTrue(text("Black 900").typeface.weight == 900)
            }
            assertTrue(text("Italic").typeface.isItalic)
            val boldItalic = text("Bold italic").typeface
            assertTrue(boldItalic.isItalic && boldItalic.isBold)

            val lines = android.graphics.Paint.UNDERLINE_TEXT_FLAG or
                android.graphics.Paint.STRIKE_THRU_TEXT_FLAG
            assertTrue(
                text("Underlined").paintFlags and lines == android.graphics.Paint.UNDERLINE_TEXT_FLAG
            )
            assertTrue(
                text("Struck through").paintFlags and lines ==
                    android.graphics.Paint.STRIKE_THRU_TEXT_FLAG
            )
            // a text without a decoration has neither line
            assertTrue(text("Italic").paintFlags and lines == 0)

            assertTrue(text("LETTER SPACING 2").letterSpacing > 0f)
            assertTrue(text("Italic").letterSpacing == 0f)

            // One line is as tall as the line height asks, not as the font is.
            val single = text("One line, 40 high")
            assertTrue(single.layout.lineCount == 1)
            assertTrue(
                "one line is 40dp tall, was ${dp(single, single.height)}",
                kotlin.math.abs(dp(single, single.height) - 40f) < 1f
            )

            // Every line of a paragraph has the line height, and the frame
            // was measured for exactly those lines: nothing is cut off.
            val paragraph = android.widget.TextView::class.java.cast(
                text(
                    "Line height 28: this paragraph wraps onto several lines, and every one " +
                        "of them is twenty-eight points tall."
                )
            )!!
            val count = paragraph.layout.lineCount
            assertTrue("the paragraph wraps", count >= 2)
            assertTrue(
                "$count lines of 28dp, was ${dp(paragraph, paragraph.height)}",
                kotlin.math.abs(dp(paragraph, paragraph.height) - 28f * count) < 1.5f
            )
            assertTrue(paragraph.layout.height <= paragraph.height)

            // A font file replaces the system font; a missing one does not.
            val system = text("Italic").typeface
            assertTrue(text("A font from a file").typeface != android.graphics.Typeface.DEFAULT)
            assertTrue(!text("A font from a file").typeface.isItalic && system.isItalic)
            assertTrue(
                text("A missing font file falls back").typeface == android.graphics.Typeface.DEFAULT
            )

            // A rich text is one view; its parts are spans in the string.
            val rich = text("Rich text: bold, italic, teal, underlined and large.")
            val spanned = rich.text as android.text.Spanned
            fun <T> spans(word: String, kind: Class<T>): Array<T> {
                val start = spanned.toString().indexOf(word)
                return spanned.getSpans(start, start + word.length, kind)
            }
            assertTrue(spans("underlined", android.text.style.UnderlineSpan::class.java).size == 1)
            assertTrue(spans("bold", android.text.style.UnderlineSpan::class.java).isEmpty())
            val large = spans("large", android.text.style.AbsoluteSizeSpan::class.java).single()
            assertTrue(kotlin.math.abs(dp(rich, large.size) - 24f) < 1f)
            // The largest part decides how tall its line is: nothing is cut off.
            assertTrue(rich.layout.height <= rich.height)
            assertTrue(dp(rich, rich.height) > 24f)
        }
    }

    /**
     * The layout additions (wrapping, positioned children, long presses,
     * icons) and the widgets that are assembled from containers.
     */
    @Test
    fun layoutAdditionsAndComposedWidgetsWork() {
        ActivityScenario.launch(MainActivity::class.java).use { scenario ->
            fun <T : android.view.View> find(kind: Class<T>, what: String, test: (T) -> Boolean): T {
                var found: T? = null
                scenario.onActivity { activity ->
                    found = findRustRoot(activity.window.decorView)?.findFirst(kind, test)
                }
                return found ?: throw AssertionError("no $what")
            }
            fun text(content: String) = find(android.widget.TextView::class.java, "text \"$content\"") {
                it.text.toString() == content
            }
            fun described(label: String) = find(android.view.View::class.java, "view \"$label\"") {
                it.contentDescription?.toString() == label
            }
            fun onScreen(view: android.view.View): android.graphics.Rect {
                val at = IntArray(2)
                view.getLocationOnScreen(at)
                return android.graphics.Rect(at[0], at[1], at[0] + view.width, at[1] + view.height)
            }
            fun dp(view: android.view.View, pixels: Int): Float =
                pixels / view.resources.displayMetrics.density

            openPage("Wrap & position")
            // The six chips do not fit on one line, so the row wraps.
            val first = onScreen(text("Rust"))
            val wrapped = onScreen(text("TypeScript"))
            assertTrue("the last chips are on a second line", wrapped.top > first.bottom)
            assertTrue("the second line starts at the left edge", wrapped.left < onScreen(text("Kotlin")).left)
            onView(withText("Kotlin")).perform(click())
            awaitText("Picked: Rust, Kotlin")

            // A positioned child is held at the stack's edges.
            val stack = onScreen(described("Positioned stack"))
            val corner = onScreen(text("NEW"))
            assertTrue(kotlin.math.abs(dp(text("NEW"), stack.right - corner.right) - 8f) < 1f)
            assertTrue(kotlin.math.abs(dp(text("NEW"), corner.top - stack.top) - 8f) < 1f)
            val bottom = onScreen(text("Held at the bottom edge"))
            assertTrue(bottom.bottom == stack.bottom && bottom.left == stack.left && bottom.right == stack.right)

            // A maximum width wraps the text early.
            val narrow = described("Narrow text") as android.widget.TextView
            assertTrue(kotlin.math.abs(dp(narrow, narrow.width) - 160f) < 1f)
            assertTrue(narrow.layout.lineCount > 1)

            swipeTo("Tap me, or press and hold")
            // An icon the application has is drawn; a name it lacks is not.
            assertTrue((described("Add icon") as android.widget.ImageView).drawable != null)
            assertTrue((described("Missing icon") as android.widget.ImageView).drawable == null)
            onView(withText("Tap me, or press and hold")).perform(click())
            awaitText("Taps: 1 · Holds: 0")
            onView(withText("Tap me, or press and hold"))
                .perform(androidx.test.espresso.action.ViewActions.longClick())
            awaitText("Taps: 1 · Holds: 1")
            tapBack()

            openPage("Display pieces")
            awaitText("A card")
            // The badge shows the count, and lies partly outside its icon.
            val badge = onScreen(text("3"))
            val icon = onScreen(described("Unread icon"))
            assertTrue(badge.right > icon.right && badge.top < icon.top)
            onView(withText("Add unread")).perform(click())
            awaitText("Unread: 4")
            awaitText("4")
            onView(withText("Wi-Fi")).perform(click())
            awaitText("Tile taps: 1")
            // The switch inside the tile keeps its own taps.
            onView(withContentDescription("Wi-Fi switch")).perform(click())
            awaitText("Off")
            awaitText("Tile taps: 1")
            swipeTo("Reset tags")
            onView(withContentDescription("Remove urgent")).perform(click())
            awaitNoText("urgent")
            awaitText("draft")
            swipeTo("Button taps: 0")
            onView(withContentDescription("Share item")).perform(click())
            awaitText("Button taps: 1")
            tapBack()

            openPage("Composed inputs")
            onView(withText("Advanced")).perform(click())
            awaitText("Hidden until expanded")
            onView(withText("Advanced")).perform(click())
            awaitNoText("Hidden until expanded")
            onView(withContentDescription("Increase")).perform(click())
            awaitText("Quantity: 3")
            onView(withContentDescription("Decrease")).perform(click())
            onView(withContentDescription("Decrease")).perform(click())
            awaitText("Quantity: 1")
            // At the end of the range the button does nothing.
            onView(withContentDescription("Decrease")).perform(click())
            awaitText("Quantity: 1")
            swipeTo("To payment")
            onView(withText("To payment")).perform(click())
            awaitText("How do you pay?")
            awaitNoText("Where should it go?")
            tapBack()

            openPage("Grid")
            awaitText("A list with three equally wide items on a line.")
            val one = onScreen(described("Tile 1"))
            val two = onScreen(described("Tile 2"))
            val three = onScreen(described("Tile 3"))
            val four = onScreen(described("Tile 4"))
            assertTrue(one.top == two.top && two.top == three.top)
            assertTrue(kotlin.math.abs(one.width() - two.width()) <= 1)
            assertTrue(kotlin.math.abs(two.width() - three.width()) <= 1)
            assertTrue(four.left == one.left && four.top > one.bottom)
            assertTrue(kotlin.math.abs(dp(described("Tile 1"), two.left - one.right) - 8f) < 1f)
        }
    }
}
