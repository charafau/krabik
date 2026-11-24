package com.example.krabik_ui_dsl

import androidx.test.core.app.ActivityScenario
import androidx.test.espresso.Espresso.onView
import androidx.test.espresso.action.ViewActions.click
import androidx.test.espresso.action.ViewActions.swipeUp
import androidx.test.espresso.assertion.ViewAssertions.matches
import androidx.test.espresso.matcher.ViewMatchers.isDisplayed
import androidx.test.espresso.matcher.ViewMatchers.isRoot
import androidx.test.espresso.matcher.ViewMatchers.withText
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Test
import org.junit.runner.RunWith

/**
 * Values cross between Rust and a plugin's Kotlin as Java objects. The
 * bridge page sends the harness's echo plugin a value of every kind the
 * bridge carries and shows whether the same value came back.
 */
@RunWith(AndroidJUnit4::class)
class PluginBridgeTest {

    @Test
    fun everyKindOfValueCrossesToKotlinAndBack() {
        ActivityScenario.launch(MainActivity::class.java).use {
            // The entry is the last one; swipe the page to its end.
            onView(isRoot()).perform(swipeUp())
            onView(isRoot()).perform(swipeUp())
            Thread.sleep(800)
            onView(withText("Plugin bridge")).perform(click())

            // A struct with every field type, and unboxed arguments.
            waitForText("Echo: same")
            // A failure the plugin reports, with its code and message.
            waitForText("Refuse: refused (not today)")
            // A stream's events, sent from another thread.
            waitForText("Count: 3")
        }
    }

    /** The answers arrive asynchronously; waits up to ten seconds for `text`. */
    private fun waitForText(text: String) {
        val deadline = System.currentTimeMillis() + 10_000
        while (true) {
            try {
                onView(withText(text)).check(matches(isDisplayed()))
                return
            } catch (error: Throwable) {
                if (System.currentTimeMillis() > deadline) throw error
                Thread.sleep(200)
            }
        }
    }
}
