//! The `container` widget on iOS.

use crate::host::NodeEvent;
use crate::ios::ViewHandle;
use crate::ios::events::dispatch_selected;
use crate::ios::events::{dispatch, dispatch_click};
use crate::ios::schedule;
use crate::ios::widgets::{Content, RenderNode, Site};
use crate::tree::NodeId;
use crate::ui::{Axis, ContainerProps, Drag, GesturePhase, MenuProps, Pinch};
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_core_foundation::CGPoint;
use objc2_foundation::{NSArray, NSString};
use objc2_ui_kit::{
    NSObjectUIAccessibility, UIAction, UIButton, UIButtonType, UIContextMenuConfiguration,
    UIContextMenuInteraction, UIContextMenuInteractionDelegate, UIGestureRecognizer,
    UIGestureRecognizerDelegate, UIGestureRecognizerState, UILongPressGestureRecognizer, UIMenu,
    UIMenuElement, UIMenuElementAttributes, UIMenuElementState, UIPanGestureRecognizer,
    UIPinchGestureRecognizer, UIRotationGestureRecognizer, UITapGestureRecognizer, UIView,
    UIViewAutoresizing,
};
use std::cell::{Cell, RefCell};
use std::ptr::NonNull;

/// The node a tap target reports for.
pub(crate) struct TapTargetIvars {
    handle: u64,
    host: u64,
    id: NodeId,
    /// The menu a long press opens, while the container has one.
    context_menu: RefCell<Option<Retained<UIMenu>>>,
    /// The one direction a drag may start in, or `None` for any.
    drag_axis: Cell<Option<Axis>>,
    /// The pinch so far. UIKit recognizes the scale and the turn of two
    /// fingers separately; the application hears about them as one.
    pinch: Cell<PinchState>,
}

/// The two halves of a pinch, as UIKit last reported them.
#[derive(Clone, Copy, Default)]
struct PinchState {
    /// How many of the pinch and rotation recognizers are under way.
    active: u8,
    scale: f32,
    rotation: f32,
}

objc2::define_class!(
    // A gesture recognizer calls a selector on a target object; a plain
    // `UIView` has no block-based action as a `UIControl` does.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "KrabikTapTarget"]
    #[ivars = TapTargetIvars]
    pub(crate) struct TapTarget;

    unsafe impl NSObjectProtocol for TapTarget {}

    unsafe impl UIGestureRecognizerDelegate for TapTarget {
        #[unsafe(method(gestureRecognizerShouldBegin:))]
        fn should_begin(&self, recognizer: &UIGestureRecognizer) -> bool {
            // A drag with an axis starts only along it, so a scroll view
            // around the container keeps the other direction.
            let any: &AnyObject = recognizer.as_ref();
            match (any.downcast_ref::<UIPanGestureRecognizer>(), self.ivars().drag_axis.get()) {
                (Some(pan), Some(Axis::Horizontal)) => {
                    let velocity = pan.velocityInView(None);
                    velocity.x.abs() > velocity.y.abs()
                }
                (Some(pan), Some(Axis::Vertical)) => {
                    let velocity = pan.velocityInView(None);
                    velocity.y.abs() > velocity.x.abs()
                }
                _ => true,
            }
        }

        #[unsafe(method(gestureRecognizer:shouldRecognizeSimultaneouslyWithGestureRecognizer:))]
        fn simultaneously(
            &self,
            recognizer: &UIGestureRecognizer,
            other: &UIGestureRecognizer,
        ) -> bool {
            // The scale and the turn of the same two fingers are one pinch.
            let two_finger = |recognizer: &UIGestureRecognizer| {
                let any: &AnyObject = recognizer.as_ref();
                any.downcast_ref::<UIPinchGestureRecognizer>().is_some()
                    || any.downcast_ref::<UIRotationGestureRecognizer>().is_some()
            };
            two_finger(recognizer)
                && two_finger(other)
                && recognizer.view().as_deref() == other.view().as_deref()
        }
    }

    unsafe impl UIContextMenuInteractionDelegate for TapTarget {
        #[unsafe(method_id(contextMenuInteraction:configurationForMenuAtLocation:))]
        fn menu_configuration(
            &self,
            _interaction: &UIContextMenuInteraction,
            _location: CGPoint,
        ) -> Option<Retained<UIContextMenuConfiguration>> {
            let menu = self.ivars().context_menu.borrow().clone();
            menu.map(|menu| menu_configuration(menu, self.mtm()))
        }
    }

    impl TapTarget {
        #[unsafe(method(tapped:))]
        fn tapped(&self, _recognizer: &UITapGestureRecognizer) {
            let ivars = self.ivars();
            let (handle, host, id) = (ivars.handle, ivars.host, ivars.id);
            schedule(move || dispatch_click(handle, host, id));
        }

        #[unsafe(method(held:))]
        fn held(&self, recognizer: &UILongPressGestureRecognizer) {
            // The recognizer keeps reporting while the finger moves and when
            // it lifts; the press counts once, when it is recognized.
            if recognizer.state() != UIGestureRecognizerState::Began {
                return;
            }
            let ivars = self.ivars();
            let (handle, host, id) = (ivars.handle, ivars.host, ivars.id);
            schedule(move || dispatch(handle, host, id, NodeEvent::LongPress));
        }

        #[unsafe(method(doubleTapped:))]
        fn double_tapped(&self, _recognizer: &UITapGestureRecognizer) {
            self.report(NodeEvent::DoubleTap);
        }

        #[unsafe(method(panned:))]
        fn panned(&self, recognizer: &UIPanGestureRecognizer) {
            let Some(phase) = phase_of(recognizer.state()) else {
                return;
            };
            // Measured in the window, so a container the application moves
            // under the finger does not change the numbers.
            let moved = recognizer.translationInView(None);
            let velocity = if phase == GesturePhase::End {
                recognizer.velocityInView(None)
            } else {
                CGPoint::new(0.0, 0.0)
            };
            self.report(NodeEvent::Drag(Drag {
                phase,
                dx: moved.x as f32,
                dy: moved.y as f32,
                velocity_x: velocity.x as f32,
                velocity_y: velocity.y as f32,
            }));
        }

        #[unsafe(method(pinched:))]
        fn pinched(&self, recognizer: &UIPinchGestureRecognizer) {
            let scale = recognizer.scale() as f32;
            self.pinch_step(recognizer.state(), |state| state.scale = scale);
        }

        #[unsafe(method(rotated:))]
        fn rotated(&self, recognizer: &UIRotationGestureRecognizer) {
            let rotation = recognizer.rotation() as f32;
            self.pinch_step(recognizer.state(), |state| state.rotation = rotation);
        }
    }
);

/// The phase a recognizer's state stands for; `None` for a state that is
/// not a step of a gesture.
fn phase_of(state: UIGestureRecognizerState) -> Option<GesturePhase> {
    if state == UIGestureRecognizerState::Began {
        Some(GesturePhase::Start)
    } else if state == UIGestureRecognizerState::Changed {
        Some(GesturePhase::Update)
    } else if state == UIGestureRecognizerState::Ended {
        Some(GesturePhase::End)
    } else if state == UIGestureRecognizerState::Cancelled
        || state == UIGestureRecognizerState::Failed
    {
        Some(GesturePhase::Cancel)
    } else {
        None
    }
}

impl TapTarget {
    /// Sends `event` for this container on the next turn of the main queue.
    fn report(&self, event: NodeEvent) {
        let ivars = self.ivars();
        let (handle, host, id) = (ivars.handle, ivars.host, ivars.id);
        schedule(move || dispatch(handle, host, id, event));
    }

    /// One report of the pinch or the rotation recognizer, merged into one
    /// pinch: it starts with the first of the two and ends with the last.
    fn pinch_step(&self, state: UIGestureRecognizerState, apply: impl FnOnce(&mut PinchState)) {
        let Some(phase) = phase_of(state) else {
            return;
        };
        let mut pinch = self.ivars().pinch.get();
        let phase = match phase {
            GesturePhase::Start => {
                pinch.active += 1;
                if pinch.active == 1 {
                    pinch.scale = 1.0;
                    pinch.rotation = 0.0;
                    GesturePhase::Start
                } else {
                    GesturePhase::Update
                }
            }
            GesturePhase::Update => GesturePhase::Update,
            ended => {
                pinch.active = pinch.active.saturating_sub(1);
                if pinch.active == 0 {
                    ended
                } else {
                    GesturePhase::Update
                }
            }
        };
        apply(&mut pinch);
        self.ivars().pinch.set(pinch);
        self.report(NodeEvent::Pinch(Pinch {
            phase,
            scale: pinch.scale,
            rotation: pinch.rotation,
        }));
    }
}

/// A context menu configuration that shows `menu`.
fn menu_configuration(
    menu: Retained<UIMenu>,
    mtm: MainThreadMarker,
) -> Retained<UIContextMenuConfiguration> {
    let provider = RcBlock::new(move |_suggested: NonNull<NSArray<UIMenuElement>>| {
        Retained::autorelease_ptr(menu.clone())
    });
    // SAFETY: the provider is a valid block that returns a menu the caller
    // takes over; the configuration copies the block.
    unsafe {
        UIContextMenuConfiguration::configurationWithIdentifier_previewProvider_actionProvider(
            None,
            std::ptr::null_mut(),
            RcBlock::as_ptr(&provider),
            mtm,
        )
    }
}

impl TapTarget {
    fn new(site: &Site) -> Retained<Self> {
        let this = Self::alloc(site.mtm).set_ivars(TapTargetIvars {
            handle: site.handle,
            host: site.host,
            id: site.node,
            context_menu: RefCell::new(None),
            drag_axis: Cell::new(None),
            pinch: Cell::new(PinchState::default()),
        });
        // SAFETY: `NSObject`'s initializer returns an initialized instance of
        // this class with the ivars already set.
        unsafe { objc2::msg_send![super(this), init] }
    }
}

/// Creates the native view of a container: a view its children are added
/// to, with a tap recognizer that [`update_container`] turns on and off.
///
/// UIKit does not let a tap recognizer on a superview begin on a control
/// such as a button or a switch, so a control inside keeps its own taps.
pub(crate) fn create(node: &RenderNode, site: &Site) -> ViewHandle {
    let view = UIView::new(site.mtm);
    let host = UIView::new(site.mtm);
    view.addSubview(&host);

    let target = TapTarget::new(site);
    // SAFETY: `tapped:` is a method of the target, which takes the
    // recognizer as its only argument. The recognizer does not retain its
    // target; the handle keeps it for as long as the view exists.
    let tap: Retained<UITapGestureRecognizer> = unsafe {
        objc2::msg_send![
            UITapGestureRecognizer::alloc(site.mtm),
            initWithTarget: &*target,
            action: objc2::sel!(tapped:),
        ]
    };
    view.addGestureRecognizer(&tap);
    // SAFETY: as above, for `held:`.
    let long_press: Retained<UILongPressGestureRecognizer> = unsafe {
        objc2::msg_send![
            UILongPressGestureRecognizer::alloc(site.mtm),
            initWithTarget: &*target,
            action: objc2::sel!(held:),
        ]
    };
    view.addGestureRecognizer(&long_press);
    ViewHandle::new(
        view,
        Content::Container {
            host,
            tap,
            long_press,
            menu_button: None,
            context_menu: None,
            gestures: Gestures::default(),
            target,
        },
        node,
    )
}

/// The parts of a container's handle that its properties change.
pub(crate) struct Parts<'a> {
    pub(crate) host: &'a UIView,
    pub(crate) tap: &'a UITapGestureRecognizer,
    pub(crate) long_press: &'a UILongPressGestureRecognizer,
    pub(crate) menu_button: &'a mut Option<Retained<UIButton>>,
    pub(crate) context_menu: &'a mut Option<Retained<UIContextMenuInteraction>>,
    pub(crate) gestures: &'a mut Gestures,
    pub(crate) target: &'a TapTarget,
}

/// The recognizers of the gestures beyond a tap and a long press. Most
/// containers never have them, so each is made when it is first needed and
/// then kept, turned off while the container has no handler for it.
#[derive(Default)]
pub(crate) struct Gestures {
    double_tap: Option<Retained<UITapGestureRecognizer>>,
    pan: Option<Retained<UIPanGestureRecognizer>>,
    pinch: Option<Retained<UIPinchGestureRecognizer>>,
    rotation: Option<Retained<UIRotationGestureRecognizer>>,
}

/// Turns the double-tap, drag and pinch recognizers on and off with the
/// container's handlers, making each the first time it is needed.
fn update_gestures(
    parts: &mut Parts<'_>,
    view: &UIView,
    props: &ContainerProps,
    mtm: MainThreadMarker,
) {
    let target = parts.target;
    target.ivars().drag_axis.set(props.drag_axis);
    let delegate = ProtocolObject::from_ref(target);

    if props.on_double_tap.is_set() && parts.gestures.double_tap.is_none() {
        // SAFETY: `doubleTapped:` is a method of the target, which takes the
        // recognizer as its only argument; the handle keeps the target.
        let double_tap: Retained<UITapGestureRecognizer> = unsafe {
            objc2::msg_send![
                UITapGestureRecognizer::alloc(mtm),
                initWithTarget: target,
                action: objc2::sel!(doubleTapped:),
            ]
        };
        double_tap.setNumberOfTapsRequired(2);
        // A single tap waits until it is clear that no second one follows.
        parts.tap.requireGestureRecognizerToFail(&double_tap);
        view.addGestureRecognizer(&double_tap);
        parts.gestures.double_tap = Some(double_tap);
    }
    if let Some(double_tap) = &parts.gestures.double_tap {
        double_tap.setEnabled(props.on_double_tap.is_set());
    }

    if props.on_drag.is_set() && parts.gestures.pan.is_none() {
        // SAFETY: as above, for `panned:`.
        let pan: Retained<UIPanGestureRecognizer> = unsafe {
            objc2::msg_send![
                UIPanGestureRecognizer::alloc(mtm),
                initWithTarget: target,
                action: objc2::sel!(panned:),
            ]
        };
        // Two fingers are a pinch, not a drag.
        pan.setMaximumNumberOfTouches(1);
        pan.setDelegate(Some(delegate));
        view.addGestureRecognizer(&pan);
        parts.gestures.pan = Some(pan);
    }
    if let Some(pan) = &parts.gestures.pan {
        pan.setEnabled(props.on_drag.is_set());
    }

    if props.on_pinch.is_set() && parts.gestures.pinch.is_none() {
        // SAFETY: as above, for `pinched:` and `rotated:`.
        let (pinch, rotation): (
            Retained<UIPinchGestureRecognizer>,
            Retained<UIRotationGestureRecognizer>,
        ) = unsafe {
            (
                objc2::msg_send![
                    UIPinchGestureRecognizer::alloc(mtm),
                    initWithTarget: target,
                    action: objc2::sel!(pinched:),
                ],
                objc2::msg_send![
                    UIRotationGestureRecognizer::alloc(mtm),
                    initWithTarget: target,
                    action: objc2::sel!(rotated:),
                ],
            )
        };
        pinch.setDelegate(Some(delegate));
        rotation.setDelegate(Some(delegate));
        view.addGestureRecognizer(&pinch);
        view.addGestureRecognizer(&rotation);
        parts.gestures.pinch = Some(pinch);
        parts.gestures.rotation = Some(rotation);
    }
    if let (Some(pinch), Some(rotation)) = (&parts.gestures.pinch, &parts.gestures.rotation) {
        pinch.setEnabled(props.on_pinch.is_set());
        rotation.setEnabled(props.on_pinch.is_set());
    }
}

/// Lets the container react to taps and long presses while it has a handler
/// for them, and gives it the menu it opens.
pub(crate) fn update_container(
    mut parts: Parts<'_>,
    props: &ContainerProps,
    mtm: MainThreadMarker,
) {
    let menu_on = |long_press: bool| {
        props
            .menu
            .as_ref()
            .filter(|menu| menu.on_long_press == long_press)
    };
    parts.tap.setEnabled(props.on_tap.is_set());
    // The system's own recognizer opens a context menu.
    parts
        .long_press
        .setEnabled(props.on_long_press.is_set() && menu_on(true).is_none());
    let Some(view) = parts.host.superview() else {
        return;
    };
    update_gestures(&mut parts, &view, props, mtm);
    let ivars = parts.target.ivars();
    let build = |menu: &MenuProps| build_menu(menu, ivars.handle, ivars.host, ivars.id, mtm);

    // A menu that opens on a tap belongs to a button, the one kind of view
    // UIKit opens a menu from without a long press. A clear button over the
    // container is that button.
    match menu_on(false) {
        Some(menu) => {
            let button = parts.menu_button.get_or_insert_with(|| {
                let button = UIButton::buttonWithType(UIButtonType::Custom, mtm);
                button.setFrame(view.bounds());
                button.setAutoresizingMask(
                    UIViewAutoresizing::FlexibleWidth | UIViewAutoresizing::FlexibleHeight,
                );
                button.setShowsMenuAsPrimaryAction(true);
                view.addSubview(&button);
                button
            });
            button.setMenu(Some(&build(menu)));
        }
        None => {
            if let Some(button) = parts.menu_button.take() {
                button.removeFromSuperview();
            }
        }
    }

    match menu_on(true) {
        Some(menu) => {
            *ivars.context_menu.borrow_mut() = Some(build(menu));
            if parts.context_menu.is_none() {
                let interaction = UIContextMenuInteraction::initWithDelegate(
                    UIContextMenuInteraction::alloc(mtm),
                    ProtocolObject::from_ref(parts.target),
                );
                view.addInteraction(ProtocolObject::from_ref(&*interaction));
                *parts.context_menu = Some(interaction);
            }
        }
        None => {
            ivars.context_menu.borrow_mut().take();
            if let Some(interaction) = parts.context_menu.take() {
                view.removeInteraction(ProtocolObject::from_ref(&*interaction));
            }
        }
    }
}

/// The platform's menu for `menu`; each line reports its index.
fn build_menu(
    menu: &MenuProps,
    handle: u64,
    host: u64,
    id: NodeId,
    mtm: MainThreadMarker,
) -> Retained<UIMenu> {
    let lines: Vec<Retained<UIMenuElement>> = menu
        .items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let block: RcBlock<dyn Fn(NonNull<UIAction>)> = RcBlock::new(move |_| {
                schedule(move || dispatch_selected(handle, host, id, index));
            });
            let image = item
                .icon
                .as_ref()
                .and_then(|icon| icon.ios_name())
                .and_then(crate::ios::images::load_icon);
            // SAFETY: the block is a valid `UIActionHandler` and is retained
            // by the action.
            let action = unsafe {
                UIAction::actionWithTitle_image_identifier_handler(
                    &NSString::from_str(&item.label),
                    image.as_deref(),
                    None,
                    RcBlock::as_ptr(&block),
                    mtm,
                )
            };
            if item.destructive {
                action.setAttributes(UIMenuElementAttributes::Destructive);
            }
            if menu.selected == Some(index) {
                action.setState(UIMenuElementState::On);
            }
            Retained::into_super(action)
        })
        .collect();
    UIMenu::menuWithChildren(&NSArray::from_retained_slice(&lines), mtm)
}

/// Announces a tappable container as a button to assistive technologies.
pub(crate) fn apply_traits(view: &UIView, props: &ContainerProps, mtm: MainThreadMarker) {
    // SAFETY: both are constant bit sets exported by UIKit.
    let traits = unsafe {
        if props.on_tap.is_set()
            || props.on_long_press.is_set()
            || props.on_double_tap.is_set()
            || props.menu.is_some()
        {
            objc2_ui_kit::UIAccessibilityTraitButton
        } else {
            objc2_ui_kit::UIAccessibilityTraitNone
        }
    };
    view.setAccessibilityTraits(traits, mtm);
}
