//! What a container reports about a drag or a pinch.
//!
//! [`Container::on_drag`](crate::ui::Container::on_drag) and
//! [`Container::on_pinch`](crate::ui::Container::on_pinch) send the
//! application one message per step of the gesture. Each carries the whole
//! gesture so far, measured from where it started, so an application keeps
//! the value it had at the start and adds to it; it never has to sum steps.

/// Where a gesture is in its life.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GesturePhase {
    /// The finger moved far enough for the gesture to be recognized. The
    /// values are those of this first step.
    #[default]
    Start,
    /// The gesture continues.
    Update,
    /// The fingers lifted. The gesture is complete.
    End,
    /// The platform took the gesture away, for example because a scroll view
    /// or a system gesture claimed the touch. An application usually puts
    /// back what it had at the start.
    Cancel,
}

/// A drag on a container: one finger moving across the screen.
///
/// Distances are in logical points and measured on the screen, from where
/// the drag started, so they stay right while the application moves the
/// container under the finger.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drag {
    /// Where the drag is in its life.
    pub phase: GesturePhase,
    /// How far the finger moved to the right since the start; negative to
    /// the left.
    pub dx: f32,
    /// How far the finger moved down since the start; negative up.
    pub dy: f32,
    /// The speed of the finger to the right when it lifted, in points per
    /// second. Zero before [`GesturePhase::End`].
    pub velocity_x: f32,
    /// The speed of the finger downwards when it lifted, in points per
    /// second. Zero before [`GesturePhase::End`].
    pub velocity_y: f32,
}

/// A pinch on a container: two fingers moving apart, together or around
/// each other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pinch {
    /// Where the pinch is in its life.
    pub phase: GesturePhase,
    /// The distance between the fingers relative to where the pinch
    /// started: 2.0 is twice as far apart, 0.5 half as far.
    pub scale: f32,
    /// How far the line between the fingers turned since the start, in
    /// radians; positive clockwise.
    pub rotation: f32,
}

impl Default for Pinch {
    fn default() -> Self {
        Self {
            phase: GesturePhase::Start,
            scale: 1.0,
            rotation: 0.0,
        }
    }
}

impl GesturePhase {
    /// The number this phase crosses to and from the platforms as.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    pub(crate) const fn from_code(code: i32) -> Self {
        match code {
            0 => Self::Start,
            1 => Self::Update,
            2 => Self::End,
            _ => Self::Cancel,
        }
    }
}
