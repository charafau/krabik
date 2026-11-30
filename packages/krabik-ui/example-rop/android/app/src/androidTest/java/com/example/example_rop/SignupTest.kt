package com.example.example_rop

import android.view.View
import androidx.test.core.app.ActivityScenario
import androidx.test.espresso.Espresso.closeSoftKeyboard
import androidx.test.espresso.Espresso.onView
import androidx.test.espresso.NoMatchingViewException
import androidx.test.espresso.action.ViewActions.click
import androidx.test.espresso.action.ViewActions.typeText
import androidx.test.espresso.assertion.ViewAssertions.matches
import androidx.test.espresso.matcher.ViewMatchers.isDisplayed
import androidx.test.espresso.matcher.ViewMatchers.withContentDescription
import androidx.test.espresso.matcher.ViewMatchers.withHint
import androidx.test.espresso.matcher.ViewMatchers.withText
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.hamcrest.Matcher
import org.junit.Test
import org.junit.runner.RunWith

/** Drives the sign-up railway down each track. */
@RunWith(AndroidJUnit4::class)
class SignupTest {

    @Test
    fun everyFieldErrorShowsAtOnce() {
        ActivityScenario.launch(MainActivity::class.java).use {
            onView(withText("Create account")).perform(click())
            waitFor(withText("Use 3 to 20 characters"))
            waitFor(withText("Enter an address like ada@example.com"))
            waitFor(withText("Use at least 8 characters"))
        }
    }

    @Test
    fun aValidFormEndsOnTheSuccessTrack() {
        ActivityScenario.launch(MainActivity::class.java).use {
            fillIn()
            onView(withText("Create account")).perform(click())
            waitFor(withText("Welcome, ada_l!"))
        }
    }

    @Test
    fun aTakenNameEndsOnTheFailureTrack() {
        ActivityScenario.launch(MainActivity::class.java).use {
            fillIn()
            onView(withContentDescription("Name is taken")).perform(click())
            onView(withText("Create account")).perform(click())
            waitFor(withText("The name \"ada_l\" is taken"))
        }
    }

    private fun fillIn() {
        onView(withHint("User name")).perform(click(), typeText("Ada_L"))
        onView(withHint("E-mail")).perform(click(), typeText("ada@example.com"))
        onView(withHint("Password")).perform(click(), typeText("lovelace1815"))
        closeSoftKeyboard()
    }

    /** Waits up to [timeoutMs] for a view matching [matcher] to be displayed. */
    private fun waitFor(matcher: Matcher<View>, timeoutMs: Long = 5_000) {
        val end = System.currentTimeMillis() + timeoutMs
        while (true) {
            try {
                onView(matcher).check(matches(isDisplayed()))
                return
            } catch (error: Throwable) {
                if (error !is NoMatchingViewException && error !is AssertionError) throw error
                if (System.currentTimeMillis() > end) throw error
                Thread.sleep(100)
            }
        }
    }
}
