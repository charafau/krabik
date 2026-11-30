//! The calls and streams on their way to a plugin's native code and back.
//!
//! The session starts a call on the UI thread; the platform answers from
//! whatever thread its native code finishes on. The answer finds its way
//! back through a number: the session records where the answer goes under a
//! fresh number, hands the number to the platform with the call, and the
//! platform's reply entry point looks it up here.
//!
//! The tables are statics of this copy of the framework, which is the copy
//! the platform's entry points belong to. Under hot reload the session keeps
//! running from this copy too, so a call started by new application code is
//! still recorded where its answer will look.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::command::{Mailbox, Reply, StreamEvent};

use super::PluginError;
use super::native::NativeObject;

/// Numbers calls and streams. Zero is never used.
static NEXT: AtomicU64 = AtomicU64::new(1);

/// Where the answers or events with one number go.
type Table<T> = Mutex<Option<HashMap<u64, (Arc<Mailbox>, T)>>>;

/// Calls that have not been answered, by number.
static CALLS: Table<Reply> = Mutex::new(None);

/// Streams that are being listened to, by number.
static STREAMS: Table<StreamEvent> = Mutex::new(None);

/// Records where the answer to a new call goes and returns its number.
pub(crate) fn begin_call(mailbox: Arc<Mailbox>, reply: Reply) -> u64 {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    CALLS
        .lock()
        .expect("plugin calls")
        .get_or_insert_with(HashMap::new)
        .insert(id, (mailbox, reply));
    id
}

/// Delivers the answer to call `id` as a message. An answer to a call that
/// was already answered, or never made, is ignored.
pub(crate) fn finish_call(id: u64, result: Result<NativeObject, PluginError>) {
    let pending = CALLS
        .lock()
        .expect("plugin calls")
        .as_mut()
        .and_then(|calls| calls.remove(&id));
    match pending {
        Some((mailbox, reply)) => mailbox.post(reply(result)),
        None => crate::log::error(&format!("plugin answered call {id}, which is not waiting")),
    }
}

/// Records where the events of a new stream go and returns its number.
pub(crate) fn begin_stream(mailbox: Arc<Mailbox>, event: StreamEvent) -> u64 {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    STREAMS
        .lock()
        .expect("plugin streams")
        .get_or_insert_with(HashMap::new)
        .insert(id, (mailbox, event));
    id
}

/// Delivers one event of stream `id` as a message, and says whether anyone
/// still listens. Events of a stream that was stopped are dropped: the
/// native side may still be sending a few, and stops when told `false`.
pub(crate) fn stream_event(id: u64, item: Result<NativeObject, PluginError>) -> bool {
    let target = STREAMS
        .lock()
        .expect("plugin streams")
        .as_ref()
        .and_then(|streams| streams.get(&id).cloned());
    match target {
        Some((mailbox, event)) => {
            mailbox.post(event(item));
            true
        }
        None => false,
    }
}

/// Forgets stream `id`, so its later events are dropped.
pub(crate) fn end_stream(id: u64) {
    if let Some(streams) = STREAMS.lock().expect("plugin streams").as_mut() {
        streams.remove(&id);
    }
}

/// The failure a platform reported with `code` and `message`.
pub(crate) fn failure(code: String, message: String) -> PluginError {
    if code == PluginError::MISSING_PLUGIN {
        PluginError::MissingPlugin { channel: message }
    } else {
        PluginError::Native { code, message }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::Parcel;
    use crate::plugin::native::HostValue;

    fn value(number: i32) -> NativeObject {
        NativeObject::host(HostValue::I32(number))
    }

    #[test]
    fn an_answer_reaches_the_mailbox_of_its_call_once() {
        let mailbox = Arc::new(Mailbox::default());
        let id = begin_call(
            mailbox.clone(),
            Box::new(|result| Box::new(result.and_then(|object| object.decode::<i32>())) as Parcel),
        );
        finish_call(id, Ok(value(1)));
        finish_call(id, Ok(value(2)));
        let parcels = mailbox.take();
        assert_eq!(parcels.len(), 1);
        let result = parcels
            .into_iter()
            .next()
            .unwrap()
            .downcast::<Result<i32, PluginError>>()
            .unwrap();
        assert_eq!(*result, Ok(1));
    }

    #[test]
    fn a_stopped_stream_drops_its_events() {
        let mailbox = Arc::new(Mailbox::default());
        let id = begin_stream(mailbox.clone(), Arc::new(|item| Box::new(item) as Parcel));
        assert!(stream_event(id, Ok(value(1))));
        end_stream(id);
        assert!(!stream_event(id, Ok(value(2))));
        assert_eq!(mailbox.take().len(), 1);
    }

    #[test]
    fn failures_name_their_cause() {
        assert_eq!(
            failure("denied".into(), "no".into()),
            PluginError::Native {
                code: "denied".into(),
                message: "no".into()
            }
        );
        assert_eq!(
            failure("missing_plugin".into(), "krabik.permissions".into()),
            PluginError::MissingPlugin {
                channel: "krabik.permissions".into()
            }
        );
    }
}
