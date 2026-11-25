package com.example.krabik_ui_dsl

import android.os.SystemClock
import android.view.InputDevice
import android.view.MotionEvent
import android.view.View
import androidx.test.core.app.ActivityScenario
import androidx.test.espresso.Espresso.onView
import androidx.test.espresso.UiController
import androidx.test.espresso.ViewAction
import androidx.test.espresso.action.GeneralLocation
import androidx.test.espresso.action.GeneralSwipeAction
import androidx.test.espresso.action.Press
import androidx.test.espresso.action.Swipe
import androidx.test.espresso.action.ViewActions.click
import androidx.test.espresso.action.ViewActions.doubleClick
import androidx.test.espresso.matcher.ViewMatchers.isDisplayed
import androidx.test.espresso.matcher.ViewMatchers.withContentDescription
import androidx.test.espresso.matcher.ViewMatchers.withText
import androidx.test.ext.junit.runners.AndroidJUnit4
import org.hamcrest.Matcher
import org.hamcrest.Matchers.startsWith
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

/** The Gestures page: a container's double tap, drag, swipe and pinch. */
@RunWith(AndroidJUnit4::class)
class GesturesTest {
    @Test
    fun containerGesturesReachTheApplication() {
        ActivityScenario.launch(MainActivity::class.java).use {
            openPage("Gestures")

            // A double tap is one double tap, not two taps.
            onView(withText(startsWith("Taps:"))).perform(doubleClick())
            awaitText("Taps: 0 · double taps: 1")
            Thread.sleep(400)
            onView(withText(startsWith("Taps:"))).perform(click())
            awaitText("Taps: 1 · double taps: 1")

            // The puck follows the finger and stays where it is let go.
            swipeTo("Swipe")
            onView(withContentDescription("Drag puck")).perform(
                GeneralSwipeAction(
                    Swipe.SLOW,
                    GeneralLocation.CENTER,
                    { view -> offsetFromCenter(view, 100f, 50f) },
                    Press.FINGER,
                ),
            )
            awaitText("Last gesture: drag end")
            onView(withText(startsWith("Drag the dot anywhere"))).check { view, _ ->
                val text = (view as android.widget.TextView).text.toString()
                assertTrue("the puck moved: $text", !text.endsWith("At 16, 16."))
            }

            // A fast sideways swipe takes the card away.
            swipeTo("Pinch")
            onView(withText(startsWith("Swipe me sideways"))).perform(
                GeneralSwipeAction(
                    Swipe.FAST,
                    GeneralLocation.CENTER_LEFT,
                    GeneralLocation.CENTER_RIGHT,
                    Press.FINGER,
                ),
            )
            awaitText("Swipe me sideways · gone 1")

            // Two fingers moving apart make the square larger, turning them
            // turns it; a double tap resets.
            swipeTo(
                "Pinch to resize and turn two fingers to rotate; a double tap resets. " +
                    "The square only grows and shrinks: the turn is shown as a number.",
            )
            onView(withText(startsWith("1.00×"))).perform(pinch(spread = 1.6f, turn = 0.6f))
            // The last-gesture line has scrolled away; the square's own text tells.
            Thread.sleep(500)
            onView(withText(startsWith("1."))).check { view, _ ->
                val text = (view as android.widget.TextView).text.toString()
                assertTrue("the square grew: $text", !text.startsWith("1.00"))
                assertTrue("the square turned: $text", !text.endsWith("\n0°"))
            }
            onView(withText(startsWith("1."))).perform(doubleClick())
            onView(withText(startsWith("1.00×"))).check { view, _ -> assertTrue(view != null) }
        }
    }

    /** A point `dx`, `dy` dips from the centre of `view`, on the screen. */
    private fun offsetFromCenter(view: View, dx: Float, dy: Float): FloatArray {
        val location = IntArray(2)
        view.getLocationOnScreen(location)
        val density = view.resources.displayMetrics.density
        return floatArrayOf(
            location[0] + view.width / 2f + dx * density,
            location[1] + view.height / 2f + dy * density,
        )
    }

    /**
     * Two fingers on `view`, moving apart until they are `spread` times as far
     * from each other and turning by `turn` radians. Espresso has no
     * multi-touch action, so the events are injected one by one.
     */
    private fun pinch(spread: Float, turn: Float) = object : ViewAction {
        override fun getConstraints(): Matcher<View> = isDisplayed()

        override fun getDescription() = "pinch"

        override fun perform(uiController: UiController, view: View) {
            val location = IntArray(2)
            view.getLocationOnScreen(location)
            val centerX = location[0] + view.width / 2f
            val centerY = location[1] + view.height / 2f
            val radius = view.width / 4f
            val down = SystemClock.uptimeMillis()

            fun pointers(step: Float): Array<MotionEvent.PointerCoords> {
                val distance = radius * (1 + (spread - 1) * step)
                val angle = turn * step
                return arrayOf(-1f, 1f).map { side ->
                    MotionEvent.PointerCoords().apply {
                        x = centerX + side * distance * kotlin.math.cos(angle)
                        y = centerY + side * distance * kotlin.math.sin(angle)
                        pressure = 1f
                        size = 1f
                    }
                }.toTypedArray()
            }
            val properties = arrayOf(0, 1).map { id ->
                MotionEvent.PointerProperties().apply {
                    this.id = id
                    toolType = MotionEvent.TOOL_TYPE_FINGER
                }
            }.toTypedArray()

            fun send(action: Int, count: Int, coords: Array<MotionEvent.PointerCoords>, time: Long) {
                val event = MotionEvent.obtain(
                    down, time, action, count, properties, coords,
                    0, 0, 1f, 1f, 0, 0, InputDevice.SOURCE_TOUCHSCREEN, 0,
                )
                uiController.injectMotionEvent(event)
                event.recycle()
            }

            var time = down
            send(MotionEvent.ACTION_DOWN, 1, pointers(0f), time)
            time += 20
            send(
                MotionEvent.ACTION_POINTER_DOWN or (1 shl MotionEvent.ACTION_POINTER_INDEX_SHIFT),
                2,
                pointers(0f),
                time,
            )
            val steps = 20
            for (index in 1..steps) {
                time += 16
                send(MotionEvent.ACTION_MOVE, 2, pointers(index / steps.toFloat()), time)
                uiController.loopMainThreadForAtLeast(16)
            }
            time += 20
            send(
                MotionEvent.ACTION_POINTER_UP or (1 shl MotionEvent.ACTION_POINTER_INDEX_SHIFT),
                2,
                pointers(1f),
                time,
            )
            time += 20
            send(MotionEvent.ACTION_UP, 1, pointers(1f), time)
            uiController.loopMainThreadUntilIdle()
        }
    }
}
