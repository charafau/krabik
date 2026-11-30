//! Values as Objective-C objects, and calls into a plugin's generated Swift
//! bridge, through the Objective-C runtime.
//!
//! The functions here are what `#[plugin]` generates calls to. A struct
//! crosses as an instance of a small `NSObject` subclass the Swift side
//! generates for it, written and read through its properties.

use std::collections::HashMap;
use std::ffi::CStr;
use std::ptr::{self, NonNull};

use block2::Block;
pub use objc2;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool, MessageReceiver, Sel};
use objc2::{Message, msg_send};
use objc2_foundation::{NSArray, NSData, NSDictionary, NSNull, NSNumber, NSString};

use super::{Keep, NativeArgs, NativeValue, Target};
use crate::plugin::PluginError;

/// The block that receives a call's answer: the value, or `nil` and a
/// failure's code and message.
pub(crate) type ReplyBlock = Block<dyn Fn(*mut AnyObject, *mut NSString, *mut NSString)>;

/// The block that receives a stream's events, like [`ReplyBlock`], and
/// returns whether the application still listens.
pub(crate) type EventBlock = Block<dyn Fn(*mut AnyObject, *mut NSString, *mut NSString) -> Bool>;

/// The last argument of a bridge method.
pub(crate) enum Last<'a> {
    Reply(&'a ReplyBlock),
    Events(&'a EventBlock),
}

/// Sends the bridge's class method for `target` with `id`, `args` and the
/// block.
pub(crate) fn start<A: NativeArgs>(
    target: &Target,
    id: u64,
    args: &A,
    last: Last<'_>,
) -> Result<(), PluginError> {
    let Some(class) = AnyClass::get(target.objc_class) else {
        return Err(PluginError::MissingPlugin {
            channel: target.channel.to_owned(),
        });
    };
    let selector = Sel::register(target.selector);
    if class.class_method(selector).is_none() {
        return Err(PluginError::Decode(format!(
            "{:?} has no method {:?}: the generated Swift is older than the Rust API; run \
             `krabik plugin generate` in the plugin",
            target.objc_class, target.selector
        )));
    }
    // SAFETY: the bridge is generated from the same API as `A`, and its
    // method takes the number, the arguments and the block.
    unsafe {
        match last {
            Last::Reply(block) => args.send(class, selector, id as i64, block),
            Last::Events(block) => args.send(class, selector, id as i64, block),
        }
    }
    Ok(())
}

/// Whether `object` is `NSNull`, which stands for `nil` in collections.
pub(crate) fn is_null(object: &AnyObject) -> bool {
    object.downcast_ref::<NSNull>().is_some()
}

/// Erases the class of an object.
pub fn any<T: Message>(object: Retained<T>) -> Retained<AnyObject> {
    // SAFETY: every Objective-C object is an `AnyObject`.
    unsafe { Retained::cast_unchecked(object) }
}

/// [`NativeValue::to_objc`] for a value passed as an object.
pub fn object_arg<T: NativeValue>(value: &T, keep: &mut Keep) -> *mut AnyObject {
    match value.to_objc_object() {
        Some(object) => {
            let pointer = Retained::as_ptr(&object).cast_mut();
            keep.push(object);
            pointer
        }
        None => ptr::null_mut(),
    }
}

/// [`NativeValue::from_objc`] for a value passed as an object.
///
/// `value` must be `nil` or a live object, as every value the Objective-C
/// runtime hands Rust is; `from_objc` is only called with those.
#[allow(clippy::not_unsafe_ptr_arg_deref)]
pub fn object_from_arg<T: NativeValue>(value: *mut AnyObject) -> Result<T, PluginError> {
    // SAFETY: the runtime passes live objects or nil; they are only read
    // while the call that passed them runs.
    let object = unsafe { value.as_ref() };
    T::from_objc_object(object.filter(|object| !is_null(object)))
}

/// A new instance of the class named `class`, such as
/// `KrabikPermissions_PlaceBox`.
pub fn new_object(class: &CStr) -> Option<Retained<AnyObject>> {
    let Some(found) = AnyClass::get(class) else {
        crate::log::error(&format!(
            "{class:?} is not in the app: the generated Swift is missing; run `krabik plugin sync`"
        ));
        return None;
    };
    // SAFETY: an `NSObject` subclass answers `new` with a new instance.
    Some(unsafe { msg_send![found, new] })
}

/// Sets a property of an instance made by [`new_object`].
pub fn set<T: NativeValue>(object: &AnyObject, setter: &CStr, value: &T) {
    let selector = Sel::register(setter);
    if !object.class().responds_to(selector) {
        crate::log::error(&format!(
            "{} has no {setter:?}: the generated Swift is older than the Rust API",
            object.class().name().to_string_lossy()
        ));
        return;
    }
    let mut keep = Keep::new();
    let value = value.to_objc(&mut keep);
    // SAFETY: the generated property has the type `T` passes.
    let () = unsafe { MessageReceiver::send_message(object, selector, (value,)) };
}

/// Reads a property of an instance a plugin sent.
pub fn get<T: NativeValue>(object: &AnyObject, getter: &CStr) -> Result<T, PluginError> {
    let selector = Sel::register(getter);
    if !object.class().responds_to(selector) {
        return Err(PluginError::Decode(format!(
            "{} has no property {getter:?}",
            object.class().name().to_string_lossy()
        )));
    }
    // SAFETY: the generated property has the type `T` reads.
    let value: T::Objc = unsafe { MessageReceiver::send_message(object, selector, ()) };
    T::from_objc(value)
}

/// Fails for `nil` where `expected` was.
pub fn required<'a>(
    value: Option<&'a AnyObject>,
    expected: &str,
) -> Result<&'a AnyObject, PluginError> {
    value.ok_or_else(|| PluginError::Decode(format!("expected {expected}, got nil")))
}

fn downcast<'a, T: objc2::DowncastTarget>(
    value: Option<&'a AnyObject>,
    expected: &str,
) -> Result<&'a T, PluginError> {
    let object = required(value, expected)?;
    object.downcast_ref::<T>().ok_or_else(|| {
        PluginError::Decode(format!(
            "expected {expected}, got an instance of {}",
            object.class().name().to_string_lossy()
        ))
    })
}

macro_rules! number {
    ($type:ty, $objc:ty, $new:ident, $read:ident, $to:expr, $from:expr) => {
        impl NativeValue for $type {
            type Objc = $objc;

            fn to_objc(&self, _keep: &mut Keep) -> $objc {
                ($to)(*self)
            }

            fn from_objc(value: $objc) -> Result<Self, PluginError> {
                Ok(($from)(value))
            }

            fn to_objc_object(&self) -> Option<Retained<AnyObject>> {
                Some(any(NSNumber::$new(*self)))
            }

            fn from_objc_object(value: Option<&AnyObject>) -> Result<Self, PluginError> {
                Ok(downcast::<NSNumber>(value, "an NSNumber")?.$read())
            }
        }
    };
}

number!(i32, i32, new_i32, as_i32, |v| v, |v| v);
number!(i64, i64, new_i64, as_i64, |v| v, |v| v);
number!(f64, f64, new_f64, as_f64, |v| v, |v| v);
number!(bool, Bool, new_bool, as_bool, Bool::new, |v: Bool| v
    .as_bool());

/// Implements the object half of [`NativeValue`] for a type passed as an
/// object.
macro_rules! as_object {
    () => {
        type Objc = *mut AnyObject;

        fn to_objc(&self, keep: &mut Keep) -> *mut AnyObject {
            object_arg(self, keep)
        }

        fn from_objc(value: *mut AnyObject) -> Result<Self, PluginError> {
            object_from_arg(value)
        }
    };
}

impl NativeValue for () {
    as_object!();

    fn to_objc_object(&self) -> Option<Retained<AnyObject>> {
        None
    }

    fn from_objc_object(_value: Option<&AnyObject>) -> Result<Self, PluginError> {
        Ok(())
    }
}

impl NativeValue for String {
    as_object!();

    fn to_objc_object(&self) -> Option<Retained<AnyObject>> {
        Some(any(NSString::from_str(self)))
    }

    fn from_objc_object(value: Option<&AnyObject>) -> Result<Self, PluginError> {
        Ok(downcast::<NSString>(value, "an NSString")?.to_string())
    }
}

impl NativeValue for Vec<u8> {
    as_object!();

    fn to_objc_object(&self) -> Option<Retained<AnyObject>> {
        Some(any(NSData::with_bytes(self)))
    }

    fn from_objc_object(value: Option<&AnyObject>) -> Result<Self, PluginError> {
        Ok(downcast::<NSData>(value, "NSData")?.to_vec())
    }
}

impl<T: NativeValue> NativeValue for Option<T> {
    as_object!();

    fn to_objc_object(&self) -> Option<Retained<AnyObject>> {
        self.as_ref().and_then(T::to_objc_object)
    }

    fn from_objc_object(value: Option<&AnyObject>) -> Result<Self, PluginError> {
        match value.filter(|object| !is_null(object)) {
            Some(object) => T::from_objc_object(Some(object)).map(Some),
            None => Ok(None),
        }
    }
}

/// An item of a collection: `nil` becomes `NSNull`.
fn item<T: NativeValue>(value: &T) -> Retained<AnyObject> {
    value
        .to_objc_object()
        .unwrap_or_else(|| any(NSNull::null()))
}

impl<T: NativeValue> NativeValue for Vec<T> {
    as_object!();

    fn to_objc_object(&self) -> Option<Retained<AnyObject>> {
        let items: Vec<Retained<AnyObject>> = self.iter().map(item).collect();
        Some(any(NSArray::from_retained_slice(&items)))
    }

    fn from_objc_object(value: Option<&AnyObject>) -> Result<Self, PluginError> {
        downcast::<NSArray>(value, "an NSArray")?
            .to_vec()
            .iter()
            .map(|item| T::from_objc_object(Some(&**item).filter(|item| !is_null(item))))
            .collect()
    }
}

impl<T: NativeValue> NativeValue for HashMap<String, T> {
    as_object!();

    fn to_objc_object(&self) -> Option<Retained<AnyObject>> {
        let keys: Vec<Retained<NSString>> =
            self.keys().map(|key| NSString::from_str(key)).collect();
        let keys: Vec<&NSString> = keys.iter().map(|key| &**key).collect();
        let values: Vec<Retained<AnyObject>> = self.values().map(item).collect();
        Some(any(
            NSDictionary::<NSString, AnyObject>::from_retained_objects(&keys, &values),
        ))
    }

    fn from_objc_object(value: Option<&AnyObject>) -> Result<Self, PluginError> {
        let dictionary = downcast::<NSDictionary>(value, "an NSDictionary")?;
        let (keys, values) = dictionary.to_vecs();
        keys.iter()
            .zip(values.iter())
            .map(|(key, value)| {
                let key = String::from_objc_object(Some(key))?;
                let value = T::from_objc_object(Some(&**value).filter(|value| !is_null(value)))?;
                Ok((key, value))
            })
            .collect()
    }
}

/// Reads the arguments of a reply or event block: the value, or the
/// failure when `code` is set.
pub(crate) fn answer(
    value: *mut AnyObject,
    code: *mut NSString,
    message: *mut NSString,
) -> Result<super::NativeObject, PluginError> {
    if let Some(code) = NonNull::new(code) {
        // SAFETY: the block is called with live strings or nil.
        let code = unsafe { code.as_ref() }.to_string();
        let message = NonNull::new(message)
            .map(|message| unsafe { message.as_ref() }.to_string())
            .unwrap_or_default();
        return Err(crate::plugin::transport::failure(code, message));
    }
    // SAFETY: the block is called with a live object or nil; retaining it
    // keeps it alive past the call.
    let object = unsafe { Retained::retain(value) };
    Ok(super::NativeObject::objc(object))
}
