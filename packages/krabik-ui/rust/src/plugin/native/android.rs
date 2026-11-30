//! Values as Java objects, and calls into a plugin's generated Kotlin
//! bridge, through JNI.
//!
//! The functions here are what `#[plugin]` generates calls to. Classes are
//! looked up by name on the UI thread, where the session makes calls and
//! renders, so the application's class loader resolves them; replies only
//! read objects they are given.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub use jni;
use jni::Env;
use jni::errors::{Error as JniError, Result as JniResult};
use jni::objects::{JByteArray, JClass, JObject, JString, JValue, JValueOwned};
use jni::refs::Global;
use jni::signature::{
    FieldSignature, MethodSignature, RuntimeFieldSignature, RuntimeMethodSignature,
};
use jni::strings::JNIString;

use super::{NativeArgs, NativeValue, Target};
use crate::plugin::PluginError;

/// A JNI failure while reading a value.
pub fn decode_error(error: JniError) -> PluginError {
    PluginError::Decode(error.to_string())
}

impl From<JniError> for PluginError {
    fn from(error: JniError) -> Self {
        decode_error(error)
    }
}

/// Classes found so far, by name.
static CLASSES: Mutex<Option<HashMap<String, Arc<Global<JClass<'static>>>>>> = Mutex::new(None);

/// The class `name`, such as `dev/krabik/permissions/Permission`.
pub fn class(env: &mut Env<'_>, name: &str) -> JniResult<Arc<Global<JClass<'static>>>> {
    if let Some(class) = CLASSES
        .lock()
        .expect("plugin classes")
        .as_ref()
        .and_then(|classes| classes.get(name))
    {
        return Ok(class.clone());
    }
    let local = env.find_class(JNIString::from(name))?;
    let class = Arc::new(env.new_global_ref(&local)?);
    env.delete_local_ref(local);
    CLASSES
        .lock()
        .expect("plugin classes")
        .get_or_insert_with(HashMap::new)
        .insert(name.to_owned(), class.clone());
    Ok(class)
}

/// Calls method `name` of `object`.
pub fn call<'local>(
    env: &mut Env<'local>,
    object: &JObject<'_>,
    name: &str,
    signature: &str,
    args: &[JValue],
) -> JniResult<JValueOwned<'local>> {
    let signature = RuntimeMethodSignature::from_str(signature)?;
    env.call_method(
        object,
        JNIString::from(name),
        MethodSignature::from(&signature),
        args,
    )
}

/// Calls static method `name` of class `class`.
pub fn call_static<'local>(
    env: &mut Env<'local>,
    class: &str,
    name: &str,
    signature: &str,
    args: &[JValue],
) -> JniResult<JValueOwned<'local>> {
    let class = self::class(env, class)?;
    let signature = RuntimeMethodSignature::from_str(signature)?;
    env.call_static_method(
        class.as_ref(),
        JNIString::from(name),
        MethodSignature::from(&signature),
        args,
    )
}

/// A new instance of `class`, made by the constructor that takes `args`;
/// each argument comes with its JNI type.
pub fn construct<'local>(
    env: &mut Env<'local>,
    class: &str,
    args: &[(String, JValueOwned<'local>)],
) -> JniResult<JObject<'local>> {
    let class = self::class(env, class)?;
    let mut signature = String::from("(");
    for (ty, _) in args {
        signature.push_str(ty);
    }
    signature.push_str(")V");
    let signature = RuntimeMethodSignature::from_str(&signature)?;
    let values: Vec<JValue> = args.iter().map(|(_, value)| value.borrow()).collect();
    env.new_object(class.as_ref(), MethodSignature::from(&signature), &values)
}

/// Field `name` of `object`, read as a `T`.
pub fn field<T: NativeValue>(
    env: &mut Env<'_>,
    object: &JObject<'_>,
    name: &str,
) -> Result<T, PluginError> {
    if object.is_null() {
        return Err(PluginError::Decode(format!(
            "expected an object with field {name}, got null"
        )));
    }
    let signature = RuntimeFieldSignature::from_str(T::java_type())?;
    let value = env.get_field(
        object,
        JNIString::from(name),
        FieldSignature::from(&signature),
    )?;
    T::from_java(env, value)
}

/// The constant `variant` of the enum class `class`.
pub fn enum_constant<'local>(
    env: &mut Env<'local>,
    class: &str,
    variant: &str,
) -> JniResult<JObject<'local>> {
    let found = self::class(env, class)?;
    let signature = RuntimeFieldSignature::from_str(format!("L{class};"))?;
    env.get_static_field(
        found.as_ref(),
        JNIString::from(variant),
        FieldSignature::from(&signature),
    )?
    .l()
}

/// The position of an enum constant in its class.
pub fn ordinal(env: &mut Env<'_>, object: &JObject<'_>) -> Result<i32, PluginError> {
    not_null(object, "an enum constant")?;
    Ok(call(env, object, "ordinal", "()I", &[])?.i()?)
}

/// Fails for a null object where `expected` was.
pub fn not_null(object: &JObject<'_>, expected: &str) -> Result<(), PluginError> {
    if object.is_null() {
        Err(PluginError::Decode(format!(
            "expected {expected}, got null"
        )))
    } else {
        Ok(())
    }
}

/// Takes the pending Java exception, if any, and describes it.
pub(crate) fn exception(env: &mut Env<'_>) -> Option<String> {
    if !env.exception_check() {
        return None;
    }
    let throwable = env.exception_occurred();
    env.exception_clear();
    let text = throwable.and_then(|throwable| {
        let text = call(env, &throwable, "toString", "()Ljava/lang/String;", &[])
            .and_then(JValueOwned::l)
            .ok()?;
        String::from_java_object(env, &text).ok()
    });
    Some(text.unwrap_or_else(|| "a Java exception".to_owned()))
}

/// Calls the bridge's static method for `target` with `id` and `args`.
pub(crate) fn start<A: NativeArgs>(
    env: &mut Env<'_>,
    target: &Target,
    id: u64,
    args: &A,
) -> Result<(), PluginError> {
    let class = match class(env, target.java_class) {
        Ok(class) => class,
        Err(_) => {
            exception(env);
            return Err(PluginError::MissingPlugin {
                channel: target.channel.to_owned(),
            });
        }
    };
    let mut signature = String::from("(J");
    A::java_types(&mut signature);
    signature.push_str(")V");
    let mut values = vec![JValueOwned::Long(id as i64)];
    let result = args.to_java(env, &mut values).and_then(|()| {
        let signature = RuntimeMethodSignature::from_str(&signature)?;
        let borrowed: Vec<JValue> = values.iter().map(JValueOwned::borrow).collect();
        env.call_static_method(
            class.as_ref(),
            JNIString::from(target.java_method),
            MethodSignature::from(&signature),
            &borrowed,
        )
    });
    match result {
        Ok(_) => Ok(()),
        Err(error) => Err(match exception(env) {
            Some(text) if text.contains("NoSuchMethodError") => PluginError::Decode(format!(
                "{}.{} has no method {}{signature}: the generated Kotlin is older than the \
                 Rust API; run `krabik plugin generate` in the plugin ({text})",
                target.channel, target.method, target.java_method
            )),
            Some(text) => PluginError::Native {
                code: "exception".to_owned(),
                message: text,
            },
            None => decode_error(error),
        }),
    }
}

macro_rules! primitive {
    ($type:ty, $java:literal, $boxed:literal, $read:literal, $variant:ident, $get:ident) => {
        impl NativeValue for $type {
            fn java_type() -> String {
                $java.to_owned()
            }

            fn java_object_type() -> String {
                format!("L{};", $boxed)
            }

            fn to_java<'local>(&self, _env: &mut Env<'local>) -> JniResult<JValueOwned<'local>> {
                Ok(JValueOwned::$variant(*self as _))
            }

            fn to_java_object<'local>(&self, env: &mut Env<'local>) -> JniResult<JObject<'local>> {
                let value = self.to_java(env)?;
                call_static(
                    env,
                    $boxed,
                    "valueOf",
                    concat!("(", $java, ")L", $boxed, ";"),
                    &[value.borrow()],
                )?
                .l()
            }

            fn from_java(_env: &mut Env<'_>, value: JValueOwned<'_>) -> Result<Self, PluginError> {
                Ok(value.$get()? as _)
            }

            fn from_java_object(
                env: &mut Env<'_>,
                object: &JObject<'_>,
            ) -> Result<Self, PluginError> {
                not_null(object, $boxed)?;
                Ok(call(env, object, $read, concat!("()", $java), &[])?.$get()? as _)
            }
        }
    };
}

primitive!(i32, "I", "java/lang/Integer", "intValue", Int, i);
primitive!(i64, "J", "java/lang/Long", "longValue", Long, j);
primitive!(f64, "D", "java/lang/Double", "doubleValue", Double, d);

impl NativeValue for bool {
    fn java_type() -> String {
        "Z".to_owned()
    }

    fn java_object_type() -> String {
        "Ljava/lang/Boolean;".to_owned()
    }

    fn to_java<'local>(&self, _env: &mut Env<'local>) -> JniResult<JValueOwned<'local>> {
        Ok(JValueOwned::Bool(*self))
    }

    fn to_java_object<'local>(&self, env: &mut Env<'local>) -> JniResult<JObject<'local>> {
        call_static(
            env,
            "java/lang/Boolean",
            "valueOf",
            "(Z)Ljava/lang/Boolean;",
            &[JValue::Bool(*self)],
        )?
        .l()
    }

    fn from_java(_env: &mut Env<'_>, value: JValueOwned<'_>) -> Result<Self, PluginError> {
        Ok(value.z()?)
    }

    fn from_java_object(env: &mut Env<'_>, object: &JObject<'_>) -> Result<Self, PluginError> {
        not_null(object, "java/lang/Boolean")?;
        Ok(call(env, object, "booleanValue", "()Z", &[])?.z()?)
    }
}

impl NativeValue for () {
    fn java_type() -> String {
        "Lkotlin/Unit;".to_owned()
    }

    fn to_java_object<'local>(&self, _env: &mut Env<'local>) -> JniResult<JObject<'local>> {
        Ok(JObject::null())
    }

    fn from_java_object(_env: &mut Env<'_>, _object: &JObject<'_>) -> Result<Self, PluginError> {
        Ok(())
    }
}

impl NativeValue for String {
    fn java_type() -> String {
        "Ljava/lang/String;".to_owned()
    }

    fn to_java_object<'local>(&self, env: &mut Env<'local>) -> JniResult<JObject<'local>> {
        Ok(env.new_string(self)?.into())
    }

    fn from_java_object(env: &mut Env<'_>, object: &JObject<'_>) -> Result<Self, PluginError> {
        not_null(object, "a String")?;
        let local = env.new_local_ref(object)?;
        let string = env.cast_local::<JString>(local)?;
        Ok(string.try_to_string(env)?)
    }
}

impl NativeValue for Vec<u8> {
    fn java_type() -> String {
        "[B".to_owned()
    }

    fn to_java_object<'local>(&self, env: &mut Env<'local>) -> JniResult<JObject<'local>> {
        Ok(env.byte_array_from_slice(self)?.into())
    }

    fn from_java_object(env: &mut Env<'_>, object: &JObject<'_>) -> Result<Self, PluginError> {
        not_null(object, "a ByteArray")?;
        let local = env.new_local_ref(object)?;
        let bytes = env.cast_local::<JByteArray>(local)?;
        Ok(env.convert_byte_array(&bytes)?)
    }
}

impl<T: NativeValue> NativeValue for Option<T> {
    fn java_type() -> String {
        T::java_object_type()
    }

    fn to_java_object<'local>(&self, env: &mut Env<'local>) -> JniResult<JObject<'local>> {
        match self {
            Some(value) => value.to_java_object(env),
            None => Ok(JObject::null()),
        }
    }

    fn from_java_object(env: &mut Env<'_>, object: &JObject<'_>) -> Result<Self, PluginError> {
        if object.is_null() {
            Ok(None)
        } else {
            T::from_java_object(env, object).map(Some)
        }
    }
}

impl<T: NativeValue> NativeValue for Vec<T> {
    fn java_type() -> String {
        "Ljava/util/List;".to_owned()
    }

    fn to_java_object<'local>(&self, env: &mut Env<'local>) -> JniResult<JObject<'local>> {
        let list = construct(
            env,
            "java/util/ArrayList",
            &[("I".to_owned(), JValueOwned::Int(self.len() as i32))],
        )?;
        for item in self {
            let item = item.to_java_object(env)?;
            call(
                env,
                &list,
                "add",
                "(Ljava/lang/Object;)Z",
                &[JValue::Object(&item)],
            )?;
            env.delete_local_ref(item);
        }
        Ok(list)
    }

    fn from_java_object(env: &mut Env<'_>, object: &JObject<'_>) -> Result<Self, PluginError> {
        not_null(object, "a List")?;
        let size = call(env, object, "size", "()I", &[])?.i()?;
        let mut items = Vec::with_capacity(size.max(0) as usize);
        for index in 0..size {
            let item = call(
                env,
                object,
                "get",
                "(I)Ljava/lang/Object;",
                &[JValue::Int(index)],
            )?
            .l()?;
            items.push(T::from_java_object(env, &item)?);
            env.delete_local_ref(item);
        }
        Ok(items)
    }
}

impl<T: NativeValue> NativeValue for HashMap<String, T> {
    fn java_type() -> String {
        "Ljava/util/Map;".to_owned()
    }

    fn to_java_object<'local>(&self, env: &mut Env<'local>) -> JniResult<JObject<'local>> {
        let map = construct(env, "java/util/HashMap", &[])?;
        for (key, value) in self {
            let key = key.to_java_object(env)?;
            let value = value.to_java_object(env)?;
            let previous = call(
                env,
                &map,
                "put",
                "(Ljava/lang/Object;Ljava/lang/Object;)Ljava/lang/Object;",
                &[JValue::Object(&key), JValue::Object(&value)],
            )?
            .l()?;
            env.delete_local_ref(previous);
            env.delete_local_ref(key);
            env.delete_local_ref(value);
        }
        Ok(map)
    }

    fn from_java_object(env: &mut Env<'_>, object: &JObject<'_>) -> Result<Self, PluginError> {
        not_null(object, "a Map")?;
        let entries = call(env, object, "entrySet", "()Ljava/util/Set;", &[])?.l()?;
        let iterator = call(env, &entries, "iterator", "()Ljava/util/Iterator;", &[])?.l()?;
        let mut map = HashMap::new();
        while call(env, &iterator, "hasNext", "()Z", &[])?.z()? {
            let entry = call(env, &iterator, "next", "()Ljava/lang/Object;", &[])?.l()?;
            let key = call(env, &entry, "getKey", "()Ljava/lang/Object;", &[])?.l()?;
            let value = call(env, &entry, "getValue", "()Ljava/lang/Object;", &[])?.l()?;
            map.insert(
                String::from_java_object(env, &key)?,
                T::from_java_object(env, &value)?,
            );
            env.delete_local_ref(key);
            env.delete_local_ref(value);
            env.delete_local_ref(entry);
        }
        Ok(map)
    }
}
