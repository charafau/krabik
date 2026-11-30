//! The declarative UI description: [`RawWidget`] and the builder macros every
//! widget uses for the shared layout and decoration methods.

use crate::scaffold::Chrome;
use crate::style::{FontWeight, Style};
use crate::widgets::LeafWidget;
use crate::widgets::{Axis, ContainerProps, ListProps, PagerProps, ScrollProps};
use std::borrow::Cow;
use std::marker::PhantomData;
use std::sync::Arc;

use crate::message::{Message, MessageMap};

/// The component-specific part of an [`RawWidget`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum WidgetKind {
    Column,
    Row,
    Spacer,
    /// Children on top of each other.
    Stack,
    /// A box around its content that can be tapped.
    Container(ContainerProps),
    Pager(PagerProps),
    /// A leaf widget; see [`LeafWidget`].
    Leaf(LeafWidget),
    Scroll(ScrollProps),
    List(ListProps),
    /// A screen's body (the only child) and the native chrome around it.
    /// The chrome only counts at the root of a screen; see
    /// [`crate::scaffold`].
    Scaffold(Box<Chrome>),
}

impl WidgetKind {
    /// A stable tag used when hashing node identifiers.
    ///
    /// The scroll axis is part of the tag: switching it rebuilds the subtree,
    /// because the native scroll container changes class. So is whether a
    /// scroll container or a list can be pulled to refresh, because a
    /// refreshable one is created inside the platform's refresh container.
    pub(crate) fn tag(&self) -> u64 {
        match self {
            Self::Column => 1,
            Self::Row => 2,
            Self::Spacer => 3,
            Self::Container(_) => 21,
            Self::Stack => 24,
            Self::Pager(_) => 20,
            // A text that can be selected is set up differently from the
            // start, so changing that builds the view again.
            Self::Leaf(LeafWidget::Text(props)) if props.selectable => 26,
            Self::Leaf(widget) => widget.tag(),
            Self::Scroll(props) => match props.axis {
                Axis::Vertical if props.refresh.is_enabled() => 22,
                Axis::Vertical => 8,
                Axis::Horizontal => 9,
            },
            Self::List(props) if props.refresh.is_enabled() => 23,
            Self::List(_) => 11,
            Self::Scaffold(_) => 27,
        }
    }
}

/// A piece of UI that reports events as messages of type `M`.
///
/// Widgets such as [`Column`](crate::ui::Column) and [`Text`](crate::ui::Text)
/// convert into a `Widget`, so they can be nested with `child` and returned
/// from a component's `view`.
pub struct Widget<M = ()> {
    raw: RawWidget,
    message: PhantomData<fn() -> M>,
}

impl<M> Widget<M> {
    pub(crate) fn from_raw(raw: RawWidget) -> Self {
        Self {
            raw,
            message: PhantomData,
        }
    }

    pub(crate) fn into_raw(self) -> RawWidget {
        self.raw
    }

    /// The untyped description, for `__style_builder!` in other crates.
    #[doc(hidden)]
    pub fn __into_raw(self) -> RawWidget {
        self.raw
    }

    /// Changes the message type, so a child component's view can be placed
    /// inside its parent's:
    ///
    /// ```ignore
    /// self.counter.view().map(Msg::Counter)
    /// ```
    pub fn map<N: 'static>(self, wrap: impl Fn(M) -> N + Send + Sync + 'static) -> Widget<N>
    where
        M: 'static,
    {
        let mut raw = self.raw;
        let wrap: MessageMap = Arc::new(move |message: Message| -> Message {
            match message.downcast::<M>() {
                Ok(message) => Box::new(wrap(*message)),
                // Not produced by this subtree; pass it through untouched.
                Err(other) => other,
            }
        });
        raw.map_messages(&wrap);
        Widget::from_raw(raw)
    }
}

/// The message type is only a marker, so a widget can be read as its
/// untyped description.
impl<M> std::ops::Deref for Widget<M> {
    type Target = RawWidget;

    fn deref(&self) -> &RawWidget {
        &self.raw
    }
}

impl<M> Clone for Widget<M> {
    fn clone(&self) -> Self {
        Self::from_raw(self.raw.clone())
    }
}

impl<M> PartialEq for Widget<M> {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
    }
}

impl<M> std::fmt::Debug for Widget<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.raw.fmt(formatter)
    }
}

/// The untyped description behind an [`Widget`]: what the engine builds,
/// lays out and diffs. Handlers inside it already produce erased messages.
#[derive(Clone, Debug, PartialEq)]
pub struct RawWidget {
    pub(crate) kind: WidgetKind,
    pub(crate) style: Style,
    pub(crate) key: Option<Cow<'static, str>>,
    pub(crate) children: Vec<RawWidget>,
}

impl RawWidget {
    /// The style, for `__style_builder!` in other crates.
    #[doc(hidden)]
    pub fn __style_mut(&mut self) -> &mut Style {
        &mut self.style
    }

    /// The key, for `__style_builder!` in other crates.
    #[doc(hidden)]
    pub fn __key_mut(&mut self) -> &mut Option<Cow<'static, str>> {
        &mut self.key
    }

    /// Creates a container widget.
    pub(crate) fn container(kind: WidgetKind) -> Self {
        Self {
            kind,
            style: Style::default(),
            key: None,
            children: Vec::new(),
        }
    }

    /// Creates a leaf widget.
    pub(crate) fn leaf(kind: WidgetKind) -> Self {
        Self {
            kind,
            style: Style::default(),
            key: None,
            children: Vec::new(),
        }
    }

    /// The children of the widget.
    pub fn children(&self) -> &[RawWidget] {
        &self.children
    }

    /// The key that identifies the widget among its siblings.
    pub fn key(&self) -> Option<&str> {
        self.key.as_deref()
    }

    /// Re-wraps every message this subtree can produce; see [`Widget::map`].
    pub(crate) fn map_messages(&mut self, wrap: &MessageMap) {
        match &mut self.kind {
            WidgetKind::Leaf(widget) => widget.map_messages(wrap),
            WidgetKind::Pager(props) => props.on_select.map(wrap),
            WidgetKind::Container(props) => props.map_messages(wrap),
            WidgetKind::Scroll(props) => props.refresh.on_refresh.map(wrap),
            WidgetKind::List(props) => props.map_messages(wrap),
            WidgetKind::Scaffold(chrome) => chrome.map_messages(wrap),
            WidgetKind::Column | WidgetKind::Row | WidgetKind::Spacer | WidgetKind::Stack => {}
        }
        for child in &mut self.children {
            child.map_messages(wrap);
        }
    }
}

/// Puts a builder's own style and key on the widget it assembled from other
/// widgets.
///
/// Such a builder keeps a shell widget only for the shared style methods to
/// write to. The style the assembled root needs is therefore set on the
/// shell when the builder is created, where the application can replace it.
pub(crate) fn finish<M>(shell: RawWidget, built: impl Into<Widget<M>>) -> Widget<M> {
    let mut raw = built.into().into_raw();
    raw.style = shell.style;
    raw.key = shell.key;
    Widget::from_raw(raw)
}

/// Adds the shared style builder methods to a component: a tuple struct
/// whose first field is the [`RawWidget`] it builds.
///
/// Exported for the views `#[plugin]` generates in other crates; inside this
/// crate it is `style_builder!`.
#[doc(hidden)]
#[macro_export]
macro_rules! __style_builder {
    ($component:ident) => {
        /// A widget that sends no messages can be used as an untyped
        /// description directly, which is what the engine consumes.
        impl From<$component<()>> for $crate::ui::RawWidget {
            fn from(component: $component<()>) -> Self {
                $crate::ui::Widget::from(component).__into_raw()
            }
        }

        impl<M> $component<M> {
            /// Sets uniform padding.
            pub fn padding(mut self, value: impl $crate::style::IntoPoints) -> Self {
                self.0.__style_mut().padding = $crate::style::EdgeInsets::all(value.into_points());
                self
            }

            /// Sets padding on each side.
            pub fn padding_each(mut self, value: $crate::style::EdgeInsets) -> Self {
                self.0.__style_mut().padding = value;
                self
            }

            /// Sets uniform margin.
            pub fn margin(mut self, value: impl $crate::style::IntoPoints) -> Self {
                self.0.__style_mut().margin = $crate::style::EdgeInsets::all(value.into_points());
                self
            }

            /// Sets margin on each side.
            pub fn margin_each(mut self, value: $crate::style::EdgeInsets) -> Self {
                self.0.__style_mut().margin = value;
                self
            }

            /// Sets a fixed width in logical points.
            pub fn width(mut self, value: impl $crate::style::IntoPoints) -> Self {
                self.0.__style_mut().width = $crate::style::Length::Points(value.into_points());
                self
            }

            /// Sets the width as a fraction of the parent's width.
            pub fn width_percent(mut self, value: impl $crate::style::IntoPoints) -> Self {
                self.0.__style_mut().width = $crate::style::Length::Percent(value.into_points());
                self
            }

            /// Sets a fixed height in logical points.
            pub fn height(mut self, value: impl $crate::style::IntoPoints) -> Self {
                self.0.__style_mut().height = $crate::style::Length::Points(value.into_points());
                self
            }

            /// Sets the height as a fraction of the parent's height.
            pub fn height_percent(mut self, value: impl $crate::style::IntoPoints) -> Self {
                self.0.__style_mut().height = $crate::style::Length::Percent(value.into_points());
                self
            }

            /// Sets the smallest width the node may have.
            pub fn min_width(mut self, value: impl $crate::style::IntoPoints) -> Self {
                self.0.__style_mut().min_width = Some(value.into_points());
                self
            }

            /// Sets the largest width the node may have.
            pub fn max_width(mut self, value: impl $crate::style::IntoPoints) -> Self {
                self.0.__style_mut().max_width = Some(value.into_points());
                self
            }

            /// Sets the smallest height the node may have.
            pub fn min_height(mut self, value: impl $crate::style::IntoPoints) -> Self {
                self.0.__style_mut().min_height = Some(value.into_points());
                self
            }

            /// Sets the largest height the node may have.
            pub fn max_height(mut self, value: impl $crate::style::IntoPoints) -> Self {
                self.0.__style_mut().max_height = Some(value.into_points());
                self
            }

            /// Holds the node at fixed distances from the edges of the
            /// [`Stack`]($crate::ui::Stack) it is a child of, on top of the
            /// stack's other children and without taking part in its size.
            pub fn positioned(mut self, inset: $crate::style::Inset) -> Self {
                self.0.__style_mut().inset = Some(inset);
                self
            }

            /// Sets the width-to-height ratio.
            pub fn aspect_ratio(mut self, ratio: f32) -> Self {
                self.0.__style_mut().aspect_ratio = Some(ratio);
                self
            }

            /// Lets the node grow into the remaining main-axis space.
            pub fn grow(mut self, value: impl $crate::style::IntoPoints) -> Self {
                self.0.__style_mut().grow = value.into_points();
                self
            }

            /// Sets the cross-axis alignment of the node's children.
            pub fn align_items(mut self, value: $crate::style::Align) -> Self {
                self.0.__style_mut().align_items = value;
                self
            }

            /// Sets the main-axis distribution of the node's children.
            pub fn justify_content(mut self, value: $crate::style::Justify) -> Self {
                self.0.__style_mut().justify_content = value;
                self
            }

            /// Takes the parent's full width.
            ///
            /// Short for `width_percent(1.0)`, which almost every screen
            /// writes many times.
            pub fn fill_width(self) -> Self {
                self.width_percent(1.0)
            }

            /// Takes the parent's full height.
            ///
            /// Short for `height_percent(1.0)`.
            pub fn fill_height(self) -> Self {
                self.height_percent(1.0)
            }

            /// Takes the parent's full width and height, the usual size of
            /// a screen's root.
            pub fn fill(self) -> Self {
                self.fill_width().fill_height()
            }

            /// Puts the node's children in its middle, on both axes.
            ///
            /// Short for `align_items(Align::Center)` together with
            /// `justify_content(Justify::Center)`, the pair a spinner or an
            /// empty state needs.
            pub fn center(self) -> Self {
                self.align_items($crate::style::Align::Center)
                    .justify_content($crate::style::Justify::Center)
            }

            /// Sets the background color: an ARGB number or a [`Color`]($crate::style::Color).
            pub fn background(mut self, color: impl Into<$crate::style::Color>) -> Self {
                self.0.__style_mut().background = Some(color.into());
                self
            }

            /// Sets a two-color background gradient.
            pub fn gradient(mut self, gradient: $crate::style::Gradient) -> Self {
                self.0.__style_mut().gradient = Some(gradient);
                self
            }

            /// Rounds the corners of the node's background and border.
            pub fn corner_radius(mut self, radius: impl $crate::style::IntoPoints) -> Self {
                self.0.__style_mut().corner_radius = radius.into_points();
                self
            }

            /// Rounds each corner of the node independently.
            pub fn corner_radii(mut self, radii: $crate::style::CornerRadii) -> Self {
                self.0.__style_mut().corner_radii = Some(radii);
                self
            }

            /// Draws a border around the node.
            pub fn border(
                mut self,
                width: impl $crate::style::IntoPoints,
                color: impl Into<$crate::style::Color>,
            ) -> Self {
                self.0.__style_mut().border =
                    Some($crate::style::Border::new(width.into_points(), color));
                self
            }

            /// Sets the opacity of the node and its children.
            pub fn opacity(mut self, opacity: f32) -> Self {
                self.0.__style_mut().opacity = Some(opacity.clamp(0.0, 1.0));
                self
            }

            /// Raises the node above its siblings with a native shadow.
            pub fn elevation(mut self, elevation: impl $crate::style::IntoPoints) -> Self {
                self.0.__style_mut().elevation = elevation.into_points().max(0.0);
                self
            }

            /// Animates this node's frame and opacity changes.
            ///
            /// A duration of zero makes subsequent changes snap.
            pub fn animate(mut self, duration_ms: u32) -> Self {
                self.0.__style_mut().animation = Some($crate::style::Animation::new(duration_ms));
                self
            }

            /// Sets the full implicit animation.
            pub fn animation(mut self, animation: $crate::style::Animation) -> Self {
                self.0.__style_mut().animation = Some(animation);
                self
            }

            /// Replaces the timing curve, keeping the current duration.
            pub fn animation_curve(mut self, curve: $crate::style::AnimationCurve) -> Self {
                let animation = self
                    .0
                    .__style_mut()
                    .animation
                    .take()
                    .unwrap_or_default()
                    .curve(curve);
                self.0.__style_mut().animation = Some(animation);
                self
            }

            /// Fades and scales the node in when it is created.
            pub fn animate_enter(mut self, duration_ms: u32) -> Self {
                self.0.__style_mut().enter = Some($crate::style::Transition::new(duration_ms));
                self
            }

            /// Fades and scales the node out before it is removed.
            pub fn animate_exit(mut self, duration_ms: u32) -> Self {
                self.0.__style_mut().exit = Some($crate::style::Transition::new(duration_ms));
                self
            }

            /// Replaces the enter transition's timing curve.
            pub fn enter_curve(mut self, curve: $crate::style::AnimationCurve) -> Self {
                let transition = self
                    .0
                    .__style_mut()
                    .enter
                    .take()
                    .unwrap_or_default()
                    .curve(curve);
                self.0.__style_mut().enter = Some(transition);
                self
            }

            /// Replaces the exit transition's timing curve.
            pub fn exit_curve(mut self, curve: $crate::style::AnimationCurve) -> Self {
                let transition = self
                    .0
                    .__style_mut()
                    .exit
                    .take()
                    .unwrap_or_default()
                    .curve(curve);
                self.0.__style_mut().exit = Some(transition);
                self
            }

            /// Enables or disables interaction with the node.
            pub fn enabled(mut self, enabled: bool) -> Self {
                self.0.__style_mut().enabled = Some(enabled);
                self
            }

            /// Sets the label announced by accessibility services.
            pub fn accessibility_label(mut self, label: impl Into<String>) -> Self {
                self.0.__style_mut().accessibility_label = Some(label.into());
                self
            }

            /// Explains the node in a small label that appears while it is
            /// pressed and held: the platform's tooltip on Android, a label
            /// above the node on iOS.
            ///
            /// It is for controls whose meaning is not written on them, an
            /// icon button above all. The node should not also react to a
            /// long press of its own.
            pub fn tooltip(mut self, text: impl Into<String>) -> Self {
                self.0.__style_mut().tooltip = Some(text.into());
                self
            }

            /// Identifies the node among its siblings across rebuilds.
            ///
            /// Keys must be unique among siblings and stable across rebuilds.
            /// Both static strings and owned `String`s are accepted, which lets
            /// list rows derive their key from the item they represent.
            pub fn key(mut self, key: impl Into<std::borrow::Cow<'static, str>>) -> Self {
                *self.0.__key_mut() = Some(key.into());
                self
            }
        }
    };
}

/// Adds the shared text styling methods to a text-bearing component.
macro_rules! text_builder {
    ($component:ident) => {
        impl<M> $component<M> {
            /// Takes the size and weight from `role` in the application's
            /// [`Typography`]($crate::typography::Typography). A size or
            /// weight set after this stays; one set before is replaced.
            pub fn style(mut self, role: $crate::typography::TextRole) -> Self {
                self.0.set_text_role(role);
                self
            }

            /// Sets the font size in logical points.
            pub fn size(mut self, size: impl $crate::style::IntoPoints) -> Self {
                self.0.set_text_size(size.into_points());
                self
            }

            /// Sets the text color: an ARGB number or a [`Color`]($crate::style::Color).
            pub fn color(mut self, color: impl Into<$crate::style::Color>) -> Self {
                self.0.set_text_color(color.into());
                self
            }

            /// Renders the text in bold.
            pub fn bold(mut self) -> Self {
                self.0.set_text_weight($crate::style::FontWeight::Bold);
                self
            }

            /// Sets the font weight.
            pub fn weight(mut self, weight: $crate::style::FontWeight) -> Self {
                self.0.set_text_weight(weight);
                self
            }
        }
    };
}

impl RawWidget {
    fn text_style(&mut self) -> Option<crate::widgets::TextStyleMut<'_>> {
        match &mut self.kind {
            WidgetKind::Leaf(widget) => widget.text_style(),
            WidgetKind::Column
            | WidgetKind::Row
            | WidgetKind::Spacer
            | WidgetKind::Stack
            | WidgetKind::Container(_)
            | WidgetKind::Pager(_)
            | WidgetKind::Scroll(_)
            | WidgetKind::List(_)
            | WidgetKind::Scaffold(_) => None,
        }
    }

    pub(crate) fn set_text_size(&mut self, size: f32) {
        if let Some(text) = self.text_style() {
            *text.size = size;
            text.typeset.mark(crate::typography::Typeset::SIZE);
        }
    }

    pub(crate) fn set_text_role(&mut self, role: crate::typography::TextRole) {
        if let Some(text) = self.text_style() {
            text.typeset.restyle(role);
        }
    }

    pub(crate) fn set_text_color(&mut self, color: crate::style::Color) {
        if let Some(text) = self.text_style() {
            *text.color = color;
        }
    }

    pub(crate) fn set_text_weight(&mut self, weight: FontWeight) {
        if let Some(text) = self.text_style() {
            *text.weight = weight;
            text.typeset.mark(crate::typography::Typeset::WEIGHT);
        }
    }
}

pub(crate) use crate::__style_builder as style_builder;
pub(crate) use text_builder;

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::engine::geometry::Size;
    use crate::engine::measure::ApproximateMeasure;
    use crate::engine::runtime::Runtime;
    use crate::engine::tree;
    use crate::host::Actions;
    use crate::ui::{Button, Column, List, Text};

    #[derive(Clone, Debug, PartialEq)]
    enum ChildMsg {
        Increment,
        Pick(usize),
    }

    #[derive(Clone, Debug, PartialEq)]
    enum ParentMsg {
        Child(ChildMsg),
        Reset,
    }

    /// Every click message the widget can produce, in tree order.
    fn click_messages<M: Clone + 'static>(element: &Widget<M>) -> Vec<M> {
        let mut runtime = Runtime::new(Box::new(ApproximateMeasure));
        runtime.update(element, Size::new(320.0, 640.0));
        tree::preorder(runtime.tree())
            .into_iter()
            .filter_map(Actions::of)
            .filter_map(|actions| actions.click.message(()))
            .map(|message| *message.downcast::<M>().expect("message type"))
            .collect()
    }

    #[test]
    fn a_child_view_is_lifted_into_its_parents_messages() {
        let child: Widget<ChildMsg> = Column::new()
            .child(Text::new("child"))
            .child(Button::new("+1").on_click(ChildMsg::Increment))
            .into();
        let parent: Widget<ParentMsg> = Column::new()
            .child(child.map(ParentMsg::Child))
            .child(Button::new("Reset").on_click(ParentMsg::Reset))
            .into();

        assert_eq!(
            click_messages(&parent),
            [ParentMsg::Child(ChildMsg::Increment), ParentMsg::Reset]
        );
    }

    #[test]
    fn a_container_tap_is_lifted_too() {
        let child: Widget<ChildMsg> = crate::ui::Container::new()
            .on_tap(ChildMsg::Increment)
            .child(Text::new("child"))
            .into();
        let parent: Widget<ParentMsg> = Column::new().child(child.map(ParentMsg::Child)).into();

        assert_eq!(
            click_messages(&parent),
            [ParentMsg::Child(ChildMsg::Increment)]
        );
    }

    #[test]
    fn mapping_also_covers_rows_a_list_builds_later() {
        let list: Widget<ChildMsg> = List::new(Arc::new(vec![0usize, 1, 2]))
            .item_height(40)
            .key(|index| index.to_string())
            .row(|index| {
                let index = *index;
                Button::new("Pick").on_click(ChildMsg::Pick(index)).into()
            })
            .into();
        let parent: Widget<ParentMsg> = Column::new()
            .height(400)
            .child(list.map(ParentMsg::Child))
            .into();

        assert_eq!(
            click_messages(&parent),
            [
                ParentMsg::Child(ChildMsg::Pick(0)),
                ParentMsg::Child(ChildMsg::Pick(1)),
                ParentMsg::Child(ChildMsg::Pick(2)),
            ]
        );
    }
}
