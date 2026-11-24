//! The code `#[plugin]` generates, used the way an application uses it.

use std::sync::Arc;

use crate::command::testing::Inline;
use crate::command::{Command, Mailbox, PlatformCall, Source, Subscription, run};
use crate::message::Message;
use crate::ui::Widget;
use crate::widget::WidgetKind;
use crate::widgets::{LeafWidget, NativeEvent, NativeViewProps};

use super::PluginError;
use super::native::{HostValue, NativeObject, NativeValue, TypedProps};

#[crate::plugin(channel = "test.sample")]
mod api {
    use std::collections::HashMap;

    /// A permission.
    pub enum Permission {
        Camera,
        Microphone,
    }

    pub struct Place {
        pub name: String,
        pub altitude: Option<f64>,
        pub tags: HashMap<String, i32>,
        pub photo: Option<Vec<u8>>,
    }

    pub trait Sample {
        fn request(permission: Permission, again: bool) -> bool;
        fn nearest(limit: i32) -> Vec<Place>;
        fn forget();
        #[stream]
        fn passing(every_metres: f64) -> Place;
    }

    #[view]
    pub struct Rating {
        #[arg]
        pub value: f64,
        pub max: i32,
        #[event]
        pub changed: f64,
        #[event]
        pub cleared: (),
    }
}

use api::{Permission, Place, Rating, Sample};

#[derive(Clone, Debug, PartialEq)]
enum Msg {
    Granted(Result<bool, PluginError>),
    Places(Result<Vec<Place>, PluginError>),
    Forgot(Result<(), PluginError>),
    Rated(f64),
    Cleared,
}

/// The one call a command makes.
fn call(command: Command<Msg>) -> PlatformCall {
    let calls = run(
        command.into_jobs(),
        &Arc::new(Mailbox::default()),
        &Inline::default(),
    );
    assert_eq!(calls.len(), 1);
    calls.into_iter().next().unwrap()
}

/// What the platform would answer with `value`.
fn native(value: HostValue) -> NativeObject {
    NativeObject::host(value)
}

fn answer(call: PlatformCall, result: Result<HostValue, PluginError>) -> Msg {
    *(call.reply)(result.map(native)).downcast::<Msg>().unwrap()
}

fn record(fields: &[(&str, HostValue)]) -> HostValue {
    HostValue::Record(
        fields
            .iter()
            .map(|(name, value)| ((*name).to_owned(), value.clone()))
            .collect(),
    )
}

#[test]
fn a_call_goes_to_the_generated_bridge_with_native_arguments() {
    let call = call(Sample::request(Permission::Microphone, true, Msg::Granted));
    let target = call.invoke.target();
    assert_eq!(target.channel, "test.sample.Sample");
    assert_eq!(Sample::CHANNEL, "test.sample.Sample");
    assert_eq!(target.method, "request");
    assert_eq!(target.java_class, "test/sample/SampleBridge");
    assert_eq!(target.java_method, "request");
    assert_eq!(target.objc_class.to_str(), Ok("KrabikUiDsl_SampleBridge"));
    assert_eq!(
        target.selector.to_str(),
        Ok("request:permission:again:reply:")
    );
    assert_eq!(
        call.invoke.host_args(),
        [HostValue::Variant(1), HostValue::Bool(true)]
    );
    assert_eq!(
        answer(call, Ok(HostValue::Bool(true))),
        Msg::Granted(Ok(true))
    );
}

#[test]
fn answers_are_read_as_the_declared_type() {
    let call = call(Sample::nearest(2, Msg::Places));
    assert_eq!(call.invoke.host_args(), [HostValue::I32(2)]);
    let places = answer(
        call,
        Ok(HostValue::List(vec![
            record(&[
                ("name", HostValue::String("Hut".into())),
                ("altitude", HostValue::F64(1200.5)),
                (
                    "tags",
                    HostValue::Map([("beds".to_owned(), HostValue::I32(4))].into()),
                ),
                ("photo", HostValue::Bytes(vec![1, 2])),
            ]),
            record(&[
                ("name", HostValue::String("Lake".into())),
                ("altitude", HostValue::Null),
                ("tags", HostValue::Map(Default::default())),
                ("photo", HostValue::Null),
            ]),
        ])),
    );
    let Msg::Places(Ok(places)) = places else {
        panic!("expected places, got {places:?}")
    };
    assert_eq!(places[0].altitude, Some(1200.5));
    assert_eq!(places[0].tags["beds"], 4);
    assert_eq!(places[0].photo, Some(vec![1, 2]));
    assert_eq!(places[1].altitude, None);

    // A method without a result answers with nothing.
    assert_eq!(
        answer(call_forget(), Ok(HostValue::Null)),
        Msg::Forgot(Ok(()))
    );
}

#[test]
fn a_value_crosses_and_comes_back_unchanged() {
    let place = Place {
        name: "Hut".into(),
        altitude: None,
        tags: [("beds".to_owned(), 4)].into(),
        photo: Some(vec![0, 255]),
    };
    let object = native(NativeValue::to_host(&place));
    assert_eq!(object.decode::<Place>(), Ok(place));
    let object = native(NativeValue::to_host(&Permission::Microphone));
    assert_eq!(object.decode::<Permission>(), Ok(Permission::Microphone));
    assert!(matches!(
        native(HostValue::Variant(7)).decode::<Permission>(),
        Err(PluginError::Decode(_))
    ));
}

fn call_forget() -> PlatformCall {
    call(Sample::forget(Msg::Forgot))
}

#[test]
fn a_wrong_answer_and_a_native_failure_are_errors() {
    let wrong = answer(
        call(Sample::request(Permission::Microphone, false, Msg::Granted)),
        Ok(HostValue::String("yes".into())),
    );
    assert!(matches!(wrong, Msg::Granted(Err(PluginError::Decode(_)))));

    let failure = PluginError::Native {
        code: "denied".into(),
        message: "no".into(),
    };
    let failed = answer(
        call(Sample::request(Permission::Microphone, false, Msg::Granted)),
        Err(failure.clone()),
    );
    assert_eq!(failed, Msg::Granted(Err(failure)));
}

#[test]
fn a_stream_is_a_subscription_with_its_arguments() {
    let subscription: Subscription<Msg> = Sample::passing("walk", 25.0, |place| {
        Msg::Places(place.map(|place| vec![place]))
    });
    assert_eq!(subscription.key, "walk");
    let Source::Plugin { invoke, event } = &subscription.source else {
        panic!("expected a plugin stream")
    };
    let target = invoke.target();
    assert_eq!(
        (target.channel, target.method),
        ("test.sample.Sample", "passing")
    );
    assert_eq!(target.selector.to_str(), Ok("passing:everyMetres:events:"));
    assert_eq!(invoke.host_args(), [HostValue::F64(25.0)]);
    let message = event(Ok(native(record(&[
        ("name", HostValue::String("Bridge".into())),
        ("altitude", HostValue::Null),
        ("tags", HostValue::Map(Default::default())),
        ("photo", HostValue::Null),
    ]))));
    let Msg::Places(Ok(places)) = *message.downcast::<Msg>().unwrap() else {
        panic!("expected a place")
    };
    assert_eq!(places[0].name, "Bridge");

    let same = Sample::passing("walk", 25.0, |_| Msg::Cleared);
    let other = Sample::passing("walk", 50.0, |_| Msg::Cleared);
    assert!(subscription.source.same_as(&same.source));
    assert!(!subscription.source.same_as(&other.source));
}

fn view_props(widget: &Widget<Msg>) -> &NativeViewProps {
    match &widget.kind {
        WidgetKind::Leaf(LeafWidget::NativeView(props)) => props,
        _ => panic!("expected a native view"),
    }
}

fn message(props: &NativeViewProps, name: &str, value: HostValue) -> Option<Msg> {
    let message: Option<Message> = props.on_named_event.message(NativeEvent {
        name: name.into(),
        value: native(value),
    });
    message.map(|message| *message.downcast::<Msg>().unwrap())
}

#[test]
fn a_view_sends_its_properties_as_one_object_and_reports_typed_events() {
    let widget: Widget<Msg> = Rating::new(3.5)
        .max(5)
        .on_changed(Msg::Rated)
        .on_cleared(Msg::Cleared)
        .height(40)
        .into();
    let props = view_props(&widget);
    assert_eq!(props.name, "test.sample.Rating");
    assert_eq!(Rating::<Msg>::NAME, "test.sample.Rating");
    assert!(props.props.is_empty());
    assert_eq!(
        props.typed.as_ref().map(TypedProps::to_host),
        Some(record(&[
            ("value", HostValue::F64(3.5)),
            ("max", HostValue::I32(5)),
        ]))
    );
    assert_eq!(
        widget.style.height,
        crate::style::Length::Points(40.0),
        "the style builders apply"
    );

    // The same properties compare equal, so nothing is sent again.
    let again: Widget<Msg> = Rating::new(3.5).max(5).into();
    assert_eq!(view_props(&again).typed, props.typed);
    let changed: Widget<Msg> = Rating::new(4.0).max(5).into();
    assert_ne!(view_props(&changed).typed, props.typed);

    assert_eq!(
        message(props, "changed", HostValue::F64(4.0)),
        Some(Msg::Rated(4.0))
    );
    assert_eq!(
        message(props, "cleared", HostValue::Null),
        Some(Msg::Cleared)
    );
    // An event nobody listens to, or a value of the wrong type, is dropped.
    assert_eq!(message(props, "unknown", HostValue::I32(1)), None);
    assert_eq!(
        message(props, "changed", HostValue::String("four".into())),
        None
    );
}

#[test]
fn a_view_without_handlers_reports_nothing() {
    let widget: Widget<Msg> = Rating::new(1.0).into();
    assert!(!view_props(&widget).on_named_event.is_set());
}
