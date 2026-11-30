//! How values cross between Rust and a plugin's Kotlin or Swift: as the
//! platform's own objects, through JNI and the Objective-C runtime. Nothing
//! is encoded into text on the way.
//!
//! A type crosses when it implements [`NativeValue`]. The framework does so
//! for the basic types, and `#[plugin]` does so for a plugin's own structs
//! and enums.
//!
//! | Rust | Kotlin | Swift |
//! |---|---|---|
//! | `bool`, `i32`, `i64`, `f64` | `Boolean`, `Int`, `Long`, `Double` | `Bool`, `Int32`, `Int64`, `Double` |
//! | `String` | `String` | `String` (`NSString`) |
//! | `Vec<u8>` | `ByteArray` | `Data` (`NSData`) |
//! | `Vec<T>` | `List<T>` (`ArrayList`) | `[T]` (`NSArray`) |
//! | `HashMap<String, T>` | `Map<String, T>` (`HashMap`) | `[String: T]` (`NSDictionary`) |
//! | `Option<T>` | `T?` | `T?` |
//! | struct | `data class` | `struct`, crossing as a generated `NSObject` |
//! | enum | `enum class` | `@objc enum` with `Int32` raw values |
//!
//! Numbers and booleans pass unboxed as arguments and fields; inside a list,
//! a map or an `Option` they are boxed (`Integer`, `NSNumber`), as both
//! platforms require.

#[cfg(target_os = "android")]
pub mod android;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub mod host;
#[cfg(target_os = "ios")]
pub mod ios;

#[cfg(test)]
pub(crate) mod tests;

use std::any::Any;
use std::ffi::CStr;
use std::fmt;
use std::sync::Arc;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub use host::HostValue;

use super::PluginError;

#[cfg(target_os = "android")]
use jni::{
    Env,
    errors::Result as JniResult,
    objects::{JObject, JValueOwned},
};
#[cfg(target_os = "ios")]
use objc2::{encode::Encode, rc::Retained, runtime::AnyObject};

/// Objects an Objective-C call borrows from Rust, kept alive until it
/// returns.
#[cfg(target_os = "ios")]
pub type Keep = Vec<Retained<AnyObject>>;

/// A value that crosses to a plugin's native code and back.
///
/// The methods for the platform being built are the only ones that exist:
/// JNI on Android, the Objective-C runtime on iOS, and [`HostValue`] on any
/// other target, where tests run.
///
/// `#[plugin]` implements this for a plugin's structs and enums. An API
/// module can only use the types the generator knows, so an implementation
/// by hand cannot appear in one yet.
pub trait NativeValue: Sized + Send + Sync + 'static {
    /// The JNI type of an argument or field of this type, such as `I` or
    /// `Ljava/lang/String;`.
    #[cfg(target_os = "android")]
    fn java_type() -> String;

    /// The JNI type of the value boxed, as it sits in a list, a map or a
    /// nullable field. The same as [`java_type`](Self::java_type) except
    /// for primitives.
    #[cfg(target_os = "android")]
    fn java_object_type() -> String {
        Self::java_type()
    }

    /// The value as an argument or field: a primitive for numbers and
    /// booleans, an object otherwise.
    #[cfg(target_os = "android")]
    fn to_java<'local>(&self, env: &mut Env<'local>) -> JniResult<JValueOwned<'local>> {
        Ok(JValueOwned::Object(self.to_java_object(env)?))
    }

    /// The value as an object; numbers and booleans boxed.
    #[cfg(target_os = "android")]
    fn to_java_object<'local>(&self, env: &mut Env<'local>) -> JniResult<JObject<'local>>;

    /// Reads an argument or field of type [`java_type`](Self::java_type).
    #[cfg(target_os = "android")]
    fn from_java(env: &mut Env<'_>, value: JValueOwned<'_>) -> Result<Self, PluginError> {
        let object = value.l().map_err(android::decode_error)?;
        Self::from_java_object(env, &object)
    }

    /// Reads an object; numbers and booleans boxed.
    #[cfg(target_os = "android")]
    fn from_java_object(env: &mut Env<'_>, object: &JObject<'_>) -> Result<Self, PluginError>;

    /// How the value is passed as an argument or property: `i32`, `i64`,
    /// `f64` or `Bool` for numbers, booleans and enums, `*mut AnyObject`
    /// otherwise.
    #[cfg(target_os = "ios")]
    type Objc: Encode;

    /// The value as an argument or property. Objects it makes are put in
    /// `keep`, which outlives the call.
    #[cfg(target_os = "ios")]
    fn to_objc(&self, keep: &mut Keep) -> Self::Objc;

    /// Reads an argument or property.
    #[cfg(target_os = "ios")]
    fn from_objc(value: Self::Objc) -> Result<Self, PluginError>;

    /// The value as an object, or `nil`; numbers and booleans boxed in
    /// `NSNumber`.
    #[cfg(target_os = "ios")]
    fn to_objc_object(&self) -> Option<Retained<AnyObject>>;

    /// Reads an object; `None` is `nil` or `NSNull`.
    #[cfg(target_os = "ios")]
    fn from_objc_object(value: Option<&AnyObject>) -> Result<Self, PluginError>;

    /// The value as the host's stand-in for native objects.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn to_host(&self) -> HostValue;

    /// Reads the host's stand-in for native objects.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn from_host(value: &HostValue) -> Result<Self, PluginError>;
}

/// A value a plugin or a native view sent to Rust, still as the platform's
/// object. [`decode`](Self::decode) reads it as the type it should be.
#[derive(Clone)]
pub struct NativeObject(Arc<Inner>);

#[cfg(target_os = "android")]
struct Inner {
    object: Option<jni::refs::Global<JObject<'static>>>,
    /// The process's virtual machine, carried so that any copy of the
    /// framework can reach it, including one loaded by hot reload whose
    /// statics are empty.
    vm: *mut jni::sys::JavaVM,
}

#[cfg(target_os = "android")]
// SAFETY: a global reference may be used and released on any thread, and
// the virtual machine pointer is valid for the life of the process.
unsafe impl Send for Inner {}
#[cfg(target_os = "android")]
// SAFETY: as above; nothing mutates through a shared `Inner`.
unsafe impl Sync for Inner {}

#[cfg(target_os = "android")]
impl Drop for Inner {
    fn drop(&mut self) {
        // Releasing the global reference needs this copy's JavaVM
        // singleton; make sure it is set.
        // SAFETY: the pointer came from a live virtual machine.
        unsafe { jni::JavaVM::from_raw(self.vm) };
    }
}

#[cfg(target_os = "ios")]
struct Inner(Option<Retained<AnyObject>>);

#[cfg(target_os = "ios")]
// SAFETY: plugins send Foundation values and generated value objects, which
// nobody mutates after they are sent.
unsafe impl Send for Inner {}
#[cfg(target_os = "ios")]
// SAFETY: as above.
unsafe impl Sync for Inner {}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
struct Inner(HostValue);

impl NativeObject {
    /// Reads the value as a `T`, or says why it is not one.
    pub fn decode<T: NativeValue>(&self) -> Result<T, PluginError> {
        #[cfg(target_os = "android")]
        {
            // SAFETY: the pointer came from a live virtual machine.
            let vm = unsafe { jni::JavaVM::from_raw(self.0.vm) };
            vm.attach_current_thread(|env| -> Result<T, PluginError> {
                match &self.0.object {
                    Some(object) => T::from_java_object(env, object),
                    None => T::from_java_object(env, &JObject::null()),
                }
            })
        }
        #[cfg(target_os = "ios")]
        {
            T::from_objc_object(self.0.0.as_deref())
        }
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            T::from_host(&self.0.0)
        }
    }

    /// Holds on to `object`, which may be null.
    #[cfg(target_os = "android")]
    pub(crate) fn java(env: &mut Env<'_>, object: &JObject<'_>) -> JniResult<Self> {
        let vm = env.get_java_vm()?.get_raw();
        let object = if object.is_null() {
            None
        } else {
            Some(env.new_global_ref(object)?)
        };
        Ok(Self(Arc::new(Inner { object, vm })))
    }

    /// Holds on to `object`; `NSNull` counts as `nil`.
    #[cfg(target_os = "ios")]
    pub(crate) fn objc(object: Option<Retained<AnyObject>>) -> Self {
        let object = object.filter(|object| !ios::is_null(object));
        Self(Arc::new(Inner(object)))
    }

    /// A value as the host's fake platform sends it.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    #[doc(hidden)]
    pub fn host(value: HostValue) -> Self {
        Self(Arc::new(Inner(value)))
    }
}

impl fmt::Debug for NativeObject {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            write!(formatter, "NativeObject({:?})", self.0.0)
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            formatter.write_str("NativeObject")
        }
    }
}

/// The same object, not an equal one: objects of the platforms have no
/// equality Rust can rely on.
impl PartialEq for NativeObject {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for NativeObject {}

/// Where a call or stream of a plugin goes. Generated by `#[plugin]`.
#[doc(hidden)]
#[derive(Debug)]
pub struct Target {
    /// The API's channel, `{plugin channel}.{Trait}`: for messages and for
    /// the host's fake platform.
    pub channel: &'static str,
    /// The method as Rust names it.
    pub method: &'static str,
    /// The generated Kotlin bridge, such as
    /// `dev/krabik/permissions/PermissionsBridge`.
    pub java_class: &'static str,
    /// The bridge's static method, named as in Kotlin.
    pub java_method: &'static str,
    /// The generated Swift bridge's Objective-C name.
    pub objc_class: &'static CStr,
    /// The bridge's class method, such as `request:permission:reply:`.
    pub selector: &'static CStr,
}

/// The arguments of one call or stream: a tuple of [`NativeValue`]s. The
/// number of the call or stream goes first, and on iOS the block that
/// answers goes last.
#[doc(hidden)]
pub trait NativeArgs: Send + Sync + PartialEq + 'static {
    /// Appends the JNI type of each argument.
    #[cfg(target_os = "android")]
    fn java_types(signature: &mut String);

    /// Appends each argument.
    #[cfg(target_os = "android")]
    fn to_java<'local>(
        &self,
        env: &mut Env<'local>,
        values: &mut Vec<JValueOwned<'local>>,
    ) -> JniResult<()>;

    /// Sends `selector` to `class` with `id`, the arguments and `last`.
    ///
    /// # Safety
    ///
    /// `class` must have a class method `selector` that takes these
    /// arguments and returns nothing.
    #[cfg(target_os = "ios")]
    unsafe fn send<L: Encode>(
        &self,
        class: &objc2::runtime::AnyClass,
        selector: objc2::runtime::Sel,
        id: i64,
        last: L,
    );

    /// The arguments as the host's fake platform sees them.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn to_host(&self) -> Vec<HostValue>;
}

macro_rules! native_args {
    ($($name:ident $index:tt),*) => {
        impl<$($name: NativeValue + PartialEq),*> NativeArgs for ($($name,)*) {
            #[cfg(target_os = "android")]
            fn java_types(_signature: &mut String) {
                $(_signature.push_str(&$name::java_type());)*
            }

            #[cfg(target_os = "android")]
            fn to_java<'local>(
                &self,
                _env: &mut Env<'local>,
                _values: &mut Vec<JValueOwned<'local>>,
            ) -> JniResult<()> {
                $(_values.push(self.$index.to_java(_env)?);)*
                Ok(())
            }

            #[cfg(target_os = "ios")]
            unsafe fn send<L: Encode>(
                &self,
                class: &objc2::runtime::AnyClass,
                selector: objc2::runtime::Sel,
                id: i64,
                last: L,
            ) {
                let mut _keep = Keep::new();
                let arguments = (id, $(self.$index.to_objc(&mut _keep),)* last);
                // SAFETY: the caller promises the method has this shape.
                let () = unsafe {
                    objc2::runtime::MessageReceiver::send_message(class, selector, arguments)
                };
            }

            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            fn to_host(&self) -> Vec<HostValue> {
                vec![$(self.$index.to_host()),*]
            }
        }
    };
}

native_args!();
native_args!(A 0);
native_args!(A 0, B 1);
native_args!(A 0, B 1, C 2);
native_args!(A 0, B 1, C 2, D 3);
native_args!(A 0, B 1, C 2, D 3, E 4);
native_args!(A 0, B 1, C 2, D 3, E 4, F 5);
native_args!(A 0, B 1, C 2, D 3, E 4, F 5, G 6);
native_args!(A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7);

/// A call or stream ready to start: where it goes and its arguments.
pub(crate) trait Invoke: Send + Sync {
    fn target(&self) -> &'static Target;

    fn args(&self) -> &dyn Any;

    /// Whether `args` are equal to this call's arguments.
    fn args_equal(&self, args: &dyn Any) -> bool;

    /// Whether `other` starts the same thing: a subscription whose
    /// invocation changes under the same key is restarted.
    fn same_as(&self, other: &dyn Invoke) -> bool {
        let (mine, theirs) = (self.target(), other.target());
        mine.channel == theirs.channel
            && mine.method == theirs.method
            && self.args_equal(other.args())
    }

    /// Calls the bridge's static method with `id` and the arguments.
    #[cfg(target_os = "android")]
    fn start(&self, env: &mut Env<'_>, id: u64) -> Result<(), PluginError>;

    /// Sends the bridge the message with `id`, the arguments and `last`,
    /// the block that answers a call or receives a stream's events.
    #[cfg(target_os = "ios")]
    fn start(&self, id: u64, last: ios::Last<'_>) -> Result<(), PluginError>;

    /// The arguments as the host's fake platform sees them.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    #[cfg_attr(not(test), allow(dead_code))]
    fn host_args(&self) -> Vec<HostValue>;
}

/// A call or stream of a plugin: [`Invoke`] for any arguments.
pub(crate) struct Invocation<A> {
    pub(crate) target: &'static Target,
    pub(crate) args: A,
}

impl<A: NativeArgs> Invoke for Invocation<A> {
    fn target(&self) -> &'static Target {
        self.target
    }

    fn args(&self) -> &dyn Any {
        &self.args
    }

    fn args_equal(&self, args: &dyn Any) -> bool {
        args.downcast_ref::<A>() == Some(&self.args)
    }

    #[cfg(target_os = "android")]
    fn start(&self, env: &mut Env<'_>, id: u64) -> Result<(), PluginError> {
        android::start(env, self.target, id, &self.args)
    }

    #[cfg(target_os = "ios")]
    fn start(&self, id: u64, last: ios::Last<'_>) -> Result<(), PluginError> {
        ios::start(self.target, id, &self.args, last)
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn host_args(&self) -> Vec<HostValue> {
        self.args.to_host()
    }
}

/// The properties of a plugin's view, as Rust last described them.
#[derive(Clone)]
pub struct TypedProps(Arc<dyn ErasedProps>);

impl TypedProps {
    pub(crate) fn new<P: NativeValue + PartialEq + fmt::Debug>(props: P) -> Self {
        Self(Arc::new(props))
    }

    /// The properties as the platform's object.
    #[cfg(target_os = "android")]
    pub(crate) fn to_java<'local>(&self, env: &mut Env<'local>) -> JniResult<JObject<'local>> {
        self.0.to_java(env)
    }

    /// The properties as the platform's object.
    #[cfg(target_os = "ios")]
    pub(crate) fn to_objc(&self) -> Option<Retained<AnyObject>> {
        self.0.to_objc()
    }

    /// The properties as the host's stand-in.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    #[allow(dead_code)]
    pub(crate) fn to_host(&self) -> HostValue {
        self.0.to_host()
    }
}

impl PartialEq for TypedProps {
    fn eq(&self, other: &Self) -> bool {
        self.0.equals(other.0.as_any())
    }
}

impl fmt::Debug for TypedProps {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.debug(formatter)
    }
}

trait ErasedProps: Send + Sync {
    fn as_any(&self) -> &dyn Any;
    fn equals(&self, other: &dyn Any) -> bool;
    fn debug(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result;
    #[cfg(target_os = "android")]
    fn to_java<'local>(&self, env: &mut Env<'local>) -> JniResult<JObject<'local>>;
    #[cfg(target_os = "ios")]
    fn to_objc(&self) -> Option<Retained<AnyObject>>;
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn to_host(&self) -> HostValue;
}

impl<P: NativeValue + PartialEq + fmt::Debug> ErasedProps for P {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn equals(&self, other: &dyn Any) -> bool {
        // Props from code replaced by hot reload are of another type, and
        // count as changed.
        other.downcast_ref::<P>() == Some(self)
    }

    fn debug(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, formatter)
    }

    #[cfg(target_os = "android")]
    fn to_java<'local>(&self, env: &mut Env<'local>) -> JniResult<JObject<'local>> {
        self.to_java_object(env)
    }

    #[cfg(target_os = "ios")]
    fn to_objc(&self) -> Option<Retained<AnyObject>> {
        self.to_objc_object()
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn to_host(&self) -> HostValue {
        NativeValue::to_host(self)
    }
}
