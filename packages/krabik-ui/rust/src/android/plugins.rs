//! Plugins on Android.
//!
//! A call goes straight to the static method of the plugin's generated
//! Kotlin bridge, with its arguments as Java values; see
//! [`crate::plugin::native`]. Answers and stream events come back through
//! the `native` methods of `KrabikPlugins` below. They take no session: an
//! answer can arrive on any thread, after the activity that asked was
//! recreated, and is delivered to the application's mailbox, which outlives
//! sessions.

use crate::android::handles::{StaticMethod, VOID, class, get as jni_handles, static_method};
use crate::android::run;
use crate::plugin::native::{Invoke, NativeObject};
use crate::plugin::{PluginError, transport};
use jni::errors::Result as JniResult;
use jni::objects::{JClass, JObject, JString};
use jni::refs::Global;
use jni::sys::{jboolean, jlong};
use jni::{Env, EnvUnowned, JValue, jni_sig, jni_str};

/// Starts the call `invoke` as call number `call`; see
/// [`Platform::invoke_plugin`](crate::host::Platform::invoke_plugin).
pub(crate) fn invoke(env: &mut Env<'_>, call: u64, invoke: &dyn Invoke) -> JniResult<()> {
    if let Err(error) = invoke.start(env, call) {
        transport::finish_call(call, Err(error));
    }
    Ok(())
}

/// Starts the stream `invoke` as stream number `stream`.
pub(crate) fn listen(env: &mut Env<'_>, stream: u64, invoke: &dyn Invoke) -> JniResult<()> {
    if let Err(error) = invoke.start(env, stream) {
        transport::stream_event(stream, Err(error));
    }
    Ok(())
}

/// Stops a stream.
pub(crate) fn cancel(env: &mut Env<'_>, stream: u64) -> JniResult<()> {
    let ids = &jni_handles(env)?.plugins;
    ids.cancel
        .call_void(env, &ids.class, &[JValue::Long(stream as jlong)])
}

/// Reads the code and message of a failure.
fn failure(env: &mut Env<'_>, code: &JString<'_>, message: &JString<'_>) -> JniResult<PluginError> {
    Ok(transport::failure(
        code.try_to_string(env)?,
        message.try_to_string(env)?,
    ))
}

/// The answer to call `call`: any object the bridge's types allow, or null.
#[unsafe(export_name = "Java_dev_krabik_ui_KrabikPlugins_nativeReply")]
pub extern "system" fn native_reply<'caller>(
    mut unenv: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    call: jlong,
    value: JObject<'caller>,
) {
    run(&mut unenv, "nativeReply", |env| {
        let value = NativeObject::java(env, &value)?;
        transport::finish_call(call as u64, Ok(value));
        Ok(())
    });
}

/// The failure of call `call`.
#[unsafe(export_name = "Java_dev_krabik_ui_KrabikPlugins_nativeFail")]
pub extern "system" fn native_fail<'caller>(
    mut unenv: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    call: jlong,
    code: JString<'caller>,
    message: JString<'caller>,
) {
    run(&mut unenv, "nativeFail", |env| {
        let error = failure(env, &code, &message)?;
        transport::finish_call(call as u64, Err(error));
        Ok(())
    });
}

/// One event of stream `stream`. Returns whether the application still
/// listens; when it does not, the plugin stops the stream.
#[unsafe(export_name = "Java_dev_krabik_ui_KrabikPlugins_nativeEvent")]
pub extern "system" fn native_event<'caller>(
    mut unenv: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    stream: jlong,
    value: JObject<'caller>,
) -> jboolean {
    run(&mut unenv, "nativeEvent", |env| {
        let value = NativeObject::java(env, &value)?;
        Ok(transport::stream_event(stream as u64, Ok(value)))
    })
}

/// A failure on stream `stream`, delivered like an event.
#[unsafe(export_name = "Java_dev_krabik_ui_KrabikPlugins_nativeStreamFail")]
pub extern "system" fn native_stream_fail<'caller>(
    mut unenv: EnvUnowned<'caller>,
    _class: JClass<'caller>,
    stream: jlong,
    code: JString<'caller>,
    message: JString<'caller>,
) -> jboolean {
    run(&mut unenv, "nativeStreamFail", |env| {
        let error = failure(env, &code, &message)?;
        Ok(transport::stream_event(stream as u64, Err(error)))
    })
}

/// The JNI handles this module uses, resolved once; see [`crate::android::handles`].
pub(crate) struct Handles {
    pub(crate) class: Global<JClass<'static>>,
    pub(crate) cancel: StaticMethod,
}

impl Handles {
    pub(crate) fn load(env: &mut Env<'_>) -> JniResult<Self> {
        let plugins = class(env, jni_str!("dev/krabik/ui/KrabikPlugins"))?;
        Ok(Self {
            cancel: static_method!(env, &plugins, "cancel", "(J)V", VOID),
            class: plugins,
        })
    }
}
