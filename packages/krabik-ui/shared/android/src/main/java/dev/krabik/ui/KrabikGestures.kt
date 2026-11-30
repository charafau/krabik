package dev.krabik.ui

import android.view.GestureDetector
import android.view.MotionEvent
import android.view.VelocityTracker
import android.view.View
import android.view.ViewConfiguration
import java.util.WeakHashMap
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.atan2
import kotlin.math.hypot

/**
 * Double taps, drags and pinches on a container.
 *
 * Rust turns them on per view with [set]. A view with any of them gets a
 * [Tracker] as its touch listener; the listener sees every touch event of the
 * view before the view does, and takes the touch over (from the view's own
 * click handling and from scrolling parents) once a drag or a pinch starts.
 *
 * Gestures are reported to the [RustRootView] the container is in, with the
 * numbers of `GestureKind` and `GesturePhase` in Rust.
 */
object KrabikGestures {
    internal const val KIND_DOUBLE_TAP = 0
    internal const val KIND_DRAG = 1
    internal const val KIND_PINCH = 2

    internal const val PHASE_START = 0
    internal const val PHASE_UPDATE = 1
    internal const val PHASE_END = 2
    internal const val PHASE_CANCEL = 3

    /** `axis` of [set]: a drag may go any way. */
    private const val AXIS_ANY = -1
    private const val AXIS_VERTICAL = 0
    private const val AXIS_HORIZONTAL = 1

    private val trackers = WeakHashMap<View, Tracker>()

    /**
     * Turns the gestures of a container on and off. `axis` is -1 for a drag in
     * any direction, 0 for vertical only and 1 for horizontal only.
     */
    @JvmStatic
    fun set(view: View, doubleTap: Boolean, drag: Boolean, axis: Int, pinch: Boolean) {
        if (!doubleTap && !drag && !pinch) {
            if (trackers.remove(view) != null) view.setOnTouchListener(null)
            return
        }
        val tracker = trackers.getOrPut(view) {
            Tracker(view).also { view.setOnTouchListener(it) }
        }
        tracker.configure(doubleTap, drag, axis, pinch)
    }

    /** The root view that reports for `view`: the nearest one around it. */
    private fun rootOf(view: View): RustRootView? {
        var parent = view.parent
        while (parent != null) {
            if (parent is RustRootView) return parent
            parent = parent.parent
        }
        return null
    }

    private class Tracker(private val view: View) : View.OnTouchListener {
        private var doubleTap = false
        private var drag = false
        private var axis = AXIS_ANY
        private var pinch = false

        private val slop = ViewConfiguration.get(view.context).scaledTouchSlop
        private val density = view.resources.displayMetrics.density
        private var detector: GestureDetector? = null
        private var velocity: VelocityTracker? = null

        /** The view's own press handling was cancelled; the touch is ours. */
        private var claimed = false
        private var dragging = false
        /** A pinch happened in this touch; no drag starts after it. */
        private var pinched = false
        private var pinching = false
        private var downX = 0f
        private var downY = 0f

        private var firstId = 0
        private var secondId = 0
        private var startDistance = 1f
        private var lastAngle = 0f
        private var rotation = 0f
        private var scale = 1f

        fun configure(doubleTap: Boolean, drag: Boolean, axis: Int, pinch: Boolean) {
            this.doubleTap = doubleTap
            this.drag = drag
            this.axis = axis
            this.pinch = pinch
            if (doubleTap && detector == null) {
                val taps = Taps()
                detector = GestureDetector(view.context, taps).apply { setOnDoubleTapListener(taps) }
            }
        }

        /**
         * Single taps and long presses while the container also takes double
         * taps: the detector tells them apart and hands them to the view's own
         * listeners, which the root view is.
         */
        private inner class Taps : GestureDetector.SimpleOnGestureListener() {
            override fun onDown(event: MotionEvent): Boolean = true

            override fun onSingleTapConfirmed(event: MotionEvent): Boolean {
                if (view.isClickable) view.performClick()
                return true
            }

            override fun onDoubleTap(event: MotionEvent): Boolean {
                report(KIND_DOUBLE_TAP, PHASE_END, 0f, 0f, 0f, 0f)
                return true
            }

            override fun onLongPress(event: MotionEvent) {
                if (view.isLongClickable) view.performLongClick()
            }
        }

        override fun onTouch(view: View, event: MotionEvent): Boolean {
            val taps = if (doubleTap) detector else null
            // A new touch starts unclaimed, before the detector sees it.
            if (event.actionMasked == MotionEvent.ACTION_DOWN) claimed = false
            if (taps != null && !claimed) taps.onTouchEvent(event)
            velocity?.addMovement(event)
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    claimed = false
                    dragging = false
                    pinching = false
                    pinched = false
                    downX = event.rawX
                    downY = event.rawY
                    velocity?.recycle()
                    velocity = VelocityTracker.obtain().also { it.addMovement(event) }
                    // A drag in any direction owns every touch that starts here.
                    if (drag && axis == AXIS_ANY) {
                        view.parent?.requestDisallowInterceptTouchEvent(true)
                    }
                    if (taps != null) {
                        view.drawableHotspotChanged(event.x, event.y)
                        view.isPressed = view.isClickable || view.isLongClickable
                        return true
                    }
                    // A view that handles touches itself stays the target and
                    // this listener keeps seeing the touch; one that does not
                    // has to be kept here.
                    return !(view.isClickable || view.isLongClickable)
                }

                MotionEvent.ACTION_POINTER_DOWN -> {
                    if (pinch && !pinching && event.pointerCount == 2) {
                        if (dragging) {
                            dragging = false
                            report(KIND_DRAG, PHASE_END, dx(event), dy(event), 0f, 0f)
                        }
                        claim(event)
                        startPinch(event)
                        return true
                    }
                }

                MotionEvent.ACTION_MOVE -> {
                    if (pinching) {
                        movePinch(event)
                        return true
                    }
                    if (drag && !dragging && !pinched && event.pointerCount == 1) {
                        val dx = event.rawX - downX
                        val dy = event.rawY - downY
                        val starts = when (axis) {
                            AXIS_HORIZONTAL -> abs(dx) > slop && abs(dx) > abs(dy)
                            AXIS_VERTICAL -> abs(dy) > slop && abs(dy) > abs(dx)
                            else -> hypot(dx, dy) > slop
                        }
                        if (starts) {
                            dragging = true
                            claim(event)
                            report(KIND_DRAG, PHASE_START, dx(event), dy(event), 0f, 0f)
                            return true
                        }
                    }
                    if (dragging) {
                        report(KIND_DRAG, PHASE_UPDATE, dx(event), dy(event), 0f, 0f)
                        return true
                    }
                }

                MotionEvent.ACTION_POINTER_UP -> {
                    if (pinching) {
                        val lifted = event.getPointerId(event.actionIndex)
                        if (lifted == firstId || lifted == secondId) {
                            pinching = false
                            report(KIND_PINCH, PHASE_END, scale, rotation, 0f, 0f)
                        }
                        return true
                    }
                }

                MotionEvent.ACTION_UP -> {
                    view.isPressed = false
                    if (dragging) {
                        dragging = false
                        val tracker = velocity
                        tracker?.computeCurrentVelocity(1000)
                        report(
                            KIND_DRAG,
                            PHASE_END,
                            dx(event),
                            dy(event),
                            (tracker?.xVelocity ?: 0f) / density,
                            (tracker?.yVelocity ?: 0f) / density,
                        )
                    }
                    if (pinching) {
                        pinching = false
                        report(KIND_PINCH, PHASE_END, scale, rotation, 0f, 0f)
                    }
                    finish()
                    return claimed || taps != null
                }

                MotionEvent.ACTION_CANCEL -> {
                    view.isPressed = false
                    if (dragging) {
                        dragging = false
                        report(KIND_DRAG, PHASE_CANCEL, dx(event), dy(event), 0f, 0f)
                    }
                    if (pinching) {
                        pinching = false
                        report(KIND_PINCH, PHASE_CANCEL, scale, rotation, 0f, 0f)
                    }
                    finish()
                    return claimed || taps != null
                }
            }
            return claimed || taps != null
        }

        private fun finish() {
            velocity?.recycle()
            velocity = null
        }

        /**
         * Takes the touch over: scrolling parents leave it alone, and the view
         * forgets the press it was tracking, so no tap or long press follows.
         */
        private fun claim(event: MotionEvent) {
            if (claimed) return
            claimed = true
            view.parent?.requestDisallowInterceptTouchEvent(true)
            val cancel = MotionEvent.obtain(event).apply { action = MotionEvent.ACTION_CANCEL }
            if (doubleTap) detector?.onTouchEvent(cancel) else view.onTouchEvent(cancel)
            cancel.recycle()
            view.isPressed = false
        }

        /** Distances on the screen, so a view moved under the finger does not change them. */
        private fun dx(event: MotionEvent) = (event.rawX - downX) / density

        private fun dy(event: MotionEvent) = (event.rawY - downY) / density

        private fun startPinch(event: MotionEvent) {
            pinching = true
            pinched = true
            firstId = event.getPointerId(0)
            secondId = event.getPointerId(1)
            startDistance = distance(event, 0, 1).coerceAtLeast(1f)
            lastAngle = angle(event, 0, 1)
            rotation = 0f
            scale = 1f
            report(KIND_PINCH, PHASE_START, scale, rotation, 0f, 0f)
        }

        private fun movePinch(event: MotionEvent) {
            val first = event.findPointerIndex(firstId)
            val second = event.findPointerIndex(secondId)
            if (first < 0 || second < 0) return
            scale = distance(event, first, second) / startDistance
            // The turn is summed step by step, so it can go past half a circle.
            val angle = angle(event, first, second)
            var step = angle - lastAngle
            if (step > PI) step -= (2 * PI).toFloat()
            if (step < -PI) step += (2 * PI).toFloat()
            rotation += step
            lastAngle = angle
            report(KIND_PINCH, PHASE_UPDATE, scale, rotation, 0f, 0f)
        }

        private fun distance(event: MotionEvent, a: Int, b: Int) =
            hypot(event.getX(b) - event.getX(a), event.getY(b) - event.getY(a))

        /** Clockwise on the screen, as y grows downwards. */
        private fun angle(event: MotionEvent, a: Int, b: Int) =
            atan2(event.getY(b) - event.getY(a), event.getX(b) - event.getX(a))

        private fun report(kind: Int, phase: Int, a: Float, b: Float, c: Float, d: Float) {
            rootOf(view)?.reportGesture(view, kind, phase, a, b, c, d)
        }
    }
}
