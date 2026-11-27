//! Gestures: double taps, drags and pinches on a container; the app moves
//! and sizes what is under the finger.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{
    Align, Axis, Color, Container, Drag, EdgeInsets, GesturePhase, Inset, Justify, Pinch, Row,
    Stack, Text, TextAlign, Widget,
};

use crate::common::{COLOR_ACCENT, COLOR_SURFACE, caption, heading, page};

/// The size of the area the puck moves in, and of the puck.
const PAD_HEIGHT: f32 = 180.0;
const PUCK: f32 = 56.0;
/// The side of the square the page pinches, at scale 1.
const PINCH_SIDE: f32 = 120.0;

// State

#[derive(Clone, Debug, PartialEq)]
pub struct GesturesState {
    taps: u32,
    double_taps: u32,
    /// Where the puck rests, and the drag moving it now.
    puck: (f32, f32),
    puck_drag: Option<Drag>,
    /// The swipe card's drag, while it is under the finger.
    swipe: Option<Drag>,
    swiped_away: u32,
    /// The scale and turn the square keeps, and the pinch changing them now.
    scale: f32,
    rotation: f32,
    pinch: Option<Pinch>,
    last: String,
}

impl Default for GesturesState {
    fn default() -> Self {
        Self {
            taps: 0,
            double_taps: 0,
            puck: (16.0, 16.0),
            puck_drag: None,
            swipe: None,
            swiped_away: 0,
            scale: 1.0,
            rotation: 0.0,
            pinch: None,
            last: "none yet".to_owned(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GesturesMsg {
    Tap,
    DoubleTap,
    Puck(Drag),
    Swipe(Drag),
    Pinch(Pinch),
    ResetPinch,
}

impl GesturesState {
    pub fn update(&mut self, msg: GesturesMsg) -> Command<GesturesMsg> {
        match msg {
            GesturesMsg::Tap => {
                self.taps += 1;
                self.last = "tap".to_owned();
            }
            GesturesMsg::DoubleTap => {
                self.double_taps += 1;
                self.last = "double tap".to_owned();
            }
            GesturesMsg::Puck(drag) => self.drag_puck(drag),
            GesturesMsg::Swipe(drag) => self.swipe(drag),
            GesturesMsg::Pinch(pinch) => self.pinch(pinch),
            GesturesMsg::ResetPinch => {
                self.scale = 1.0;
                self.rotation = 0.0;
                self.last = "reset".to_owned();
            }
        }
        Command::none()
    }
}

impl GesturesState {
    /// Where the puck is drawn: where it rests plus the drag moving it,
    /// kept inside the pad.
    fn puck_position(&self) -> (f32, f32) {
        let (dx, dy) = self.puck_drag.map_or((0.0, 0.0), |drag| (drag.dx, drag.dy));
        (
            (self.puck.0 + dx).clamp(0.0, 280.0),
            (self.puck.1 + dy).clamp(0.0, PAD_HEIGHT - PUCK),
        )
    }

    fn drag_puck(&mut self, drag: Drag) {
        self.last = format!("drag {:?}", drag.phase).to_lowercase();
        match drag.phase {
            GesturePhase::Start | GesturePhase::Update => self.puck_drag = Some(drag),
            GesturePhase::End => {
                self.puck_drag = Some(drag);
                self.puck = self.puck_position();
                self.puck_drag = None;
            }
            GesturePhase::Cancel => self.puck_drag = None,
        }
    }

    /// Far or fast enough to the side, the card counts as swiped away and
    /// comes back; otherwise it springs back.
    fn swipe(&mut self, drag: Drag) {
        self.last = format!("swipe {:?}", drag.phase).to_lowercase();
        match drag.phase {
            GesturePhase::Start | GesturePhase::Update => self.swipe = Some(drag),
            GesturePhase::End => {
                if drag.dx.abs() > 120.0 || drag.velocity_x.abs() > 800.0 {
                    self.swiped_away += 1;
                }
                self.swipe = None;
            }
            GesturePhase::Cancel => self.swipe = None,
        }
    }

    /// The scale and turn shown now: what the square keeps times the pinch
    /// under way.
    fn shown_pinch(&self) -> (f32, f32) {
        let (scale, rotation) = self
            .pinch
            .map_or((1.0, 0.0), |pinch| (pinch.scale, pinch.rotation));
        (
            (self.scale * scale).clamp(0.5, 2.0),
            self.rotation + rotation,
        )
    }

    fn pinch(&mut self, pinch: Pinch) {
        self.last = format!("pinch {:?}", pinch.phase).to_lowercase();
        match pinch.phase {
            GesturePhase::Start | GesturePhase::Update => self.pinch = Some(pinch),
            GesturePhase::End => {
                self.pinch = Some(pinch);
                (self.scale, self.rotation) = self.shown_pinch();
                self.pinch = None;
            }
            GesturePhase::Cancel => self.pinch = None,
        }
    }
}

// View

/// A double tap, a free drag, a sideways swipe and a pinch that scales and
/// turns.
pub fn view(state: &GesturesState) -> Widget<GesturesMsg> {
    page(
        "Gestures",
        "Double taps, drags and pinches on a container; the application moves and sizes what is under the finger.",
        body(state),
    )
}

fn body(state: &GesturesState) -> Vec<Widget<GesturesMsg>> {
    let (left, top) = state.puck_position();
    let swipe_dx = state.swipe.map_or(0.0, |drag| drag.dx);
    let (scale, rotation) = state.shown_pinch();
    let side = PINCH_SIDE * scale;
    vec![
        Text::new(format!("Last gesture: {}", state.last))
            .color(COLOR_ACCENT)
            .into(),
        heading::<GesturesMsg>("Double tap").into(),
        Container::new()
            .padding(16)
            .background(COLOR_SURFACE)
            .corner_radius(12)
            .width_percent(1.0)
            .on_tap(GesturesMsg::Tap)
            .on_double_tap(GesturesMsg::DoubleTap)
            .child(Text::new(format!(
                "Taps: {} · double taps: {}",
                state.taps, state.double_taps
            )))
            .into(),
        caption("A single tap is counted once it is clear that no second tap follows.").into(),
        heading::<GesturesMsg>("Drag").into(),
        Stack::new()
            .width_percent(1.0)
            .height(PAD_HEIGHT)
            .background(COLOR_SURFACE)
            .corner_radius(12)
            .child(
                Container::new()
                    .width(PUCK)
                    .height(PUCK)
                    .corner_radius(PUCK / 2.0)
                    .background(COLOR_ACCENT)
                    .positioned(Inset::new().left(left).top(top))
                    .on_drag(GesturesMsg::Puck)
                    .accessibility_label("Drag puck"),
            )
            .into(),
        caption(&format!(
            "Drag the dot anywhere; it stays where it is let go. At {left:.0}, {top:.0}."
        ))
        .into(),
        heading::<GesturesMsg>("Swipe").into(),
        Container::new()
            .padding(16)
            .width_percent(1.0)
            .background(COLOR_ACCENT)
            .corner_radius(12)
            .margin_each(EdgeInsets {
                left: swipe_dx,
                right: -swipe_dx,
                top: 0.0,
                bottom: 0.0,
            })
            .opacity((1.0 - swipe_dx.abs() / 400.0).clamp(0.3, 1.0))
            .on_drag(GesturesMsg::Swipe)
            .drag_axis(Axis::Horizontal)
            .child(
                Text::new(format!("Swipe me sideways · gone {}", state.swiped_away))
                    .color(Color::fixed(0xFFFF_FFFF)),
            )
            .into(),
        caption("A horizontal drag: the page still scrolls when the finger moves up or down.").into(),
        heading::<GesturesMsg>("Pinch").into(),
        Row::new()
            .width_percent(1.0)
            .height(PINCH_SIDE * 2.0)
            .justify_content(Justify::Center)
            .align_items(Align::Center)
            .child(
                Container::new()
                    .width(side)
                    .height(side)
                    .corner_radius(12)
                    .background(COLOR_ACCENT)
                    .on_pinch(GesturesMsg::Pinch)
                    .on_double_tap(GesturesMsg::ResetPinch)
                    .child(
                        Text::new(format!("{:.2}×\n{:.0}°", scale, rotation.to_degrees()))
                            .color(Color::fixed(0xFFFF_FFFF))
                            .text_align(TextAlign::Center),
                    )
                    .justify_content(Justify::Center)
                    .align_items(Align::Center),
            )
            .into(),
        caption(
            "Pinch to resize and turn two fingers to rotate; a double tap resets. The square only grows and shrinks: the turn is shown as a number.",
        )
        .into(),
    ]
}
