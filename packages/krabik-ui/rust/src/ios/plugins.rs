//! Plugins on iOS.
//!
//! A call goes straight to the class method of the plugin's generated Swift
//! bridge, with its arguments as Objective-C values; see
//! [`crate::plugin::native`]. The last argument is a block that the plugin
//! calls with its answer, from any thread; the answer goes to the
//! application's mailbox, so no session needs to be found for it.
//!
//! The blocks are made here, in the copy of the framework the session runs
//! from, so that under hot reload the answer finds the tables its call was
//! recorded in.

use crate::plugin::native::Invoke;
use crate::plugin::native::ios::{Last, answer};
use crate::plugin::transport;
use block2::RcBlock;
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2_foundation::NSString;

/// Starts the call `invoke` as call number `call`; see
/// [`Platform::invoke_plugin`](crate::host::Platform::invoke_plugin).
pub(crate) fn invoke(call: u64, invoke: &dyn Invoke) {
    let reply = RcBlock::new(
        move |value: *mut AnyObject, code: *mut NSString, message: *mut NSString| {
            transport::finish_call(call, answer(value, code, message));
        },
    );
    if let Err(error) = invoke.start(call, Last::Reply(&reply)) {
        transport::finish_call(call, Err(error));
    }
}

/// Starts the stream `invoke` as stream number `stream`. Its block returns
/// whether the application still listens, so the plugin stops a stream
/// nobody wants.
pub(crate) fn listen(stream: u64, invoke: &dyn Invoke) {
    let events = RcBlock::new(
        move |value: *mut AnyObject, code: *mut NSString, message: *mut NSString| -> Bool {
            Bool::new(transport::stream_event(
                stream,
                answer(value, code, message),
            ))
        },
    );
    if let Err(error) = invoke.start(stream, Last::Events(&events)) {
        transport::stream_event(stream, Err(error));
    }
}

/// Stops a stream.
pub(crate) fn cancel(stream: u64) {
    let Some(registry) = AnyClass::get(c"KrabikPlugins") else {
        crate::log::error("KrabikPlugins is not in the app; add shared/ios/KrabikPlugins.swift");
        return;
    };
    // SAFETY: the class has this method.
    let _: () = unsafe { objc2::msg_send![registry, cancel: stream as i64] };
}
