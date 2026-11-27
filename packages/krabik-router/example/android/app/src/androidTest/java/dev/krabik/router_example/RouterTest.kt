package dev.krabik.router_example

import android.content.Intent
import android.net.Uri
import android.view.View
import androidx.test.core.app.ActivityScenario
import androidx.test.core.app.ApplicationProvider
import androidx.test.espresso.Espresso.onView
import androidx.test.espresso.NoMatchingViewException
import androidx.test.espresso.action.ViewActions.click
import androidx.test.espresso.assertion.ViewAssertions.matches
import androidx.test.espresso.matcher.ViewMatchers.isClickable
import androidx.test.espresso.matcher.ViewMatchers.isDisplayed
import androidx.test.espresso.matcher.ViewMatchers.withContentDescription
import androidx.test.espresso.matcher.ViewMatchers.withText
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.hamcrest.Matcher
import org.hamcrest.Matchers.allOf
import org.junit.Test
import org.junit.runner.RunWith

/** Drives the router example: pages, the sign-in guard, tabs and deep links. */
@RunWith(AndroidJUnit4::class)
class RouterTest {

    @Test
    fun pagesGuardsAndTabs() {
        ActivityScenario.launch(MainActivity::class.java).use {
            // The splash shows while the saved session loads.
            waitFor(withText("Groceries"))

            onView(withText("Ideas")).perform(click())
            waitFor(withText("This page is at /notes/2."))

            // The editor needs a user: the login page shows instead.
            onView(withText("Edit")).perform(click())
            waitFor(withText("This page needs a signed-in user."))

            // After signing in, the editor opens by itself.
            onView(allOf(withText("Sign in"), isClickable())).perform(click())
            waitFor(withText("Save"))

            // Each tab keeps its own pages.
            onView(withContentDescription("Settings")).perform(click())
            waitFor(withText("Signed in as Ada"))
            onView(withContentDescription("Notes")).perform(click())
            waitFor(withText("Save"))
        }
    }

    @Test
    fun aLinkReachesTheRunningAppAndWaitsForTheSignIn() {
        ActivityScenario.launch(MainActivity::class.java).use {
            waitFor(withText("Groceries"))
            // As a browser or `adb shell am start -d` sends it. The activity
            // is singleTask, so the running app gets it in onNewIntent.
            val context = ApplicationProvider.getApplicationContext<android.content.Context>()
            context.startActivity(
                Intent(Intent.ACTION_VIEW, Uri.parse("router-example://settings/account/profile"))
                    .setPackage(context.packageName)
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
            )
            waitFor(withText("This page needs a signed-in user."))
            onView(allOf(withText("Sign in"), isClickable())).perform(click())
            waitFor(withText("Ada"))
        }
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
