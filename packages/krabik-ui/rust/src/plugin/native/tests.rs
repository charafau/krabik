use std::collections::HashMap;
use std::ffi::CStr;

use super::*;

/// A call to `method` on `channel` with `args`, for tests.
pub(crate) fn invocation<A: NativeArgs>(
    channel: &'static str,
    method: &'static str,
    args: A,
) -> Box<dyn Invoke> {
    let target: &'static Target = Box::leak(Box::new(Target {
        channel,
        method,
        java_class: "test/Bridge",
        java_method: method,
        objc_class: c"TestBridge",
        selector: c"call:reply:",
    }));
    Box::new(Invocation { target, args })
}

fn round_trip<T: NativeValue + PartialEq + std::fmt::Debug>(value: T) {
    let object = NativeObject::host(value.to_host());
    assert_eq!(object.decode::<T>(), Ok(value));
}

#[test]
fn basic_values_cross_unchanged() {
    round_trip(true);
    round_trip(-7_i32);
    round_trip(i64::MAX);
    round_trip(2.5_f64);
    round_trip("zażółć".to_owned());
    round_trip(vec![0_u8, 1, 255]);
    round_trip(Some(3_i32));
    round_trip(None::<String>);
    round_trip(vec![Some(1_i32), None]);
    round_trip(HashMap::from([("a".to_owned(), vec![1_i64])]));
}

#[test]
fn a_value_of_another_type_is_a_decode_error() {
    let object = NativeObject::host(HostValue::String("x".into()));
    assert!(matches!(
        object.decode::<i32>(),
        Err(PluginError::Decode(_))
    ));
    assert_eq!(
        NativeObject::host(HostValue::Null).decode::<Option<i32>>(),
        Ok(None)
    );
}

#[test]
fn invocations_are_the_same_when_target_and_arguments_are() {
    let first = invocation("c", "m", (1_i32, "a".to_owned()));
    assert!(first.same_as(invocation("c", "m", (1_i32, "a".to_owned())).as_ref()));
    assert!(!first.same_as(invocation("c", "m", (2_i32, "a".to_owned())).as_ref()));
    assert!(!first.same_as(invocation("c", "other", (1_i32, "a".to_owned())).as_ref()));
    assert!(!first.same_as(invocation("c", "m", (1_i64,)).as_ref()));
    assert_eq!(
        first.host_args(),
        vec![HostValue::I32(1), HostValue::String("a".into())]
    );
}

#[test]
fn typed_props_compare_by_value() {
    assert_eq!(TypedProps::new(1_i32), TypedProps::new(1_i32));
    assert_ne!(TypedProps::new(1_i32), TypedProps::new(2_i32));
    assert_ne!(TypedProps::new(1_i32), TypedProps::new(1_i64));
}

#[test]
fn a_target_names_both_bridges() {
    let call = invocation("c", "m", ());
    let target = call.target();
    assert_eq!(target.objc_class, c"TestBridge" as &CStr);
    assert_eq!(target.java_class, "test/Bridge");
}
