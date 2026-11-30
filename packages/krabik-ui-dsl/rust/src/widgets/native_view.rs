//! The `native_view` widget: a view the application's own platform code
//! makes.

use krabik_ui_dsl_macros::Widget;

use crate::engine::geometry::Size;
use crate::engine::measure::Measure;
use crate::message::Handler;
use crate::plugin::native::{NativeObject, TypedProps};
use crate::widget::WidgetKind;
use crate::widgets::{IntrinsicSize, LeafWidget};

/// Platform-independent properties of a native view node.
#[derive(Clone, Debug, PartialEq, Widget)]
#[widget(
    name = NativeView,
    about = "A view made by the application's own Kotlin and Swift code.\n\nThe framework draws what both platforms have in common. For anything else, a map, a camera preview, a chart from a platform library, the application registers a factory under a name on each platform (`KrabikNativeViews.register`) and places its view here:\n\n```rust\n# use krabik_ui_dsl::ui::*;\n# #[derive(Clone, Debug, PartialEq)] enum Msg { Map(String) }\n# let place = String::from(\"Kyoto\");\nlet map: Widget<Msg> = NativeView::new(\"map\")\n    .prop(\"place\", &place)\n    .height(220)\n    .on_event(Msg::Map)\n    .into();\n```\n\nThe same with [`view!`](crate::view):\n\n```rust\n# use krabik_ui_dsl::ui::*;\n# use krabik_ui_dsl::view;\n# #[derive(Clone, Debug, PartialEq)] enum Msg { Map(String) }\n# let place = String::from(\"Kyoto\");\nlet map: Widget<Msg> = view! {\n    NativeView(\"map\", height: 220, on_event: Msg::Map).prop(\"place\", &place)\n};\n```\n\nOn Android the view sits in a `FrameLayout`, on iOS in a `UIView`, which Rust lays out like any other node; the view fills it. Rust tells the view its properties, as strings, at first and whenever they change; the view reports events as strings. A name nothing is registered under shows an empty view and is logged once. Give the view a size: without one it is as wide as it may be and 200 points high.\n\nA view with typed properties and events, packaged for other apps, is a plugin; the web view and the video player come that way (`krabik-webview`, `krabik-video`).",
    new = "Creates a view from the factory registered under `name`."
)]
pub struct NativeViewProps {
    /// The name the factory is registered under on each platform.
    #[widget(arg)]
    pub name: String,
    /// What the view is told, in the order it was said.
    pub props: Vec<(String, String)>,
    /// Reports a string the view sent without naming an event.
    pub on_event: Handler<String>,
    /// Reports an event the view sent under a name; what plugin views use.
    pub on_named_event: Handler<NativeEvent>,
    /// The properties of a plugin's view, which cross as one native object
    /// instead of strings.
    pub typed: Option<TypedProps>,
}

/// An event a native view sent under a name, with its value as the
/// platform's object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeEvent {
    /// The event's name, such as `changed`.
    pub name: String,
    /// The event's value; [`NativeObject::decode`] reads it.
    pub value: NativeObject,
}

impl<M> NativeView<M> {
    /// Tells the view a property. A later value for the same key replaces
    /// the earlier one.
    pub fn prop(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        if let WidgetKind::Leaf(LeafWidget::NativeView(props)) = &mut self.0.kind {
            let (key, value) = (key.into(), value.into());
            match props
                .props
                .iter_mut()
                .find(|(existing, _)| *existing == key)
            {
                Some(entry) => entry.1 = value,
                None => props.props.push((key, value)),
            }
        }
        self
    }
}

/// The side of a native view that was given no size, in logical points.
const NATIVE_VIEW_SIZE: f32 = 200.0;

impl IntrinsicSize for NativeViewProps {
    /// Rust cannot ask a view it does not know how large it wants to be.
    fn intrinsic_size(&self, max_width: Option<f32>, _measurer: &dyn Measure) -> Size {
        Size::new(max_width.unwrap_or(NATIVE_VIEW_SIZE), NATIVE_VIEW_SIZE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::widget::Widget;

    fn props(element: &Widget) -> &NativeViewProps {
        match &element.kind {
            WidgetKind::Leaf(LeafWidget::NativeView(props)) => props,
            _ => panic!("expected a native view"),
        }
    }

    #[test]
    fn a_native_view_carries_a_name_and_its_latest_properties() {
        let element: Widget = NativeView::new("video")
            .prop("url", "a.mp4")
            .prop("muted", "true")
            .prop("url", "b.mp4")
            .into();
        let props = props(&element);
        assert_eq!(props.name, "video");
        assert_eq!(
            props.props,
            [
                ("url".to_owned(), "b.mp4".to_owned()),
                ("muted".to_owned(), "true".to_owned())
            ]
        );
        assert!(!props.on_event.is_set());
    }
}
