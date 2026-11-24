//! Values on a target without a platform: what tests use in place of Java
//! and Objective-C objects.

use std::collections::{BTreeMap, HashMap};

use super::NativeValue;
use crate::plugin::PluginError;

/// The host's stand-in for a platform object. Only tests see it: no device
/// build has it.
#[derive(Clone, Debug, PartialEq)]
pub enum HostValue {
    /// `null` or `nil`.
    Null,
    Bool(bool),
    I32(i32),
    I64(i64),
    F64(f64),
    String(String),
    Bytes(Vec<u8>),
    List(Vec<HostValue>),
    Map(BTreeMap<String, HostValue>),
    /// An instance of a plugin's struct.
    Record(BTreeMap<String, HostValue>),
    /// A variant of a plugin's enum, by position.
    Variant(i32),
}

impl HostValue {
    /// Field `name` of a record.
    pub fn field<T: NativeValue>(&self, name: &str) -> Result<T, PluginError> {
        match self {
            HostValue::Record(fields) => T::from_host(fields.get(name).unwrap_or(&HostValue::Null)),
            other => Err(unexpected("a record", other)),
        }
    }

    /// The position of a variant.
    pub fn variant(&self) -> Result<i32, PluginError> {
        match self {
            HostValue::Variant(index) => Ok(*index),
            other => Err(unexpected("an enum variant", other)),
        }
    }
}

/// Says that `value` is not what was expected.
pub fn unexpected(expected: &str, value: &HostValue) -> PluginError {
    PluginError::Decode(format!("expected {expected}, got {value:?}"))
}

macro_rules! primitive {
    ($type:ty, $variant:ident, $name:literal) => {
        impl NativeValue for $type {
            fn to_host(&self) -> HostValue {
                HostValue::$variant(self.clone())
            }

            fn from_host(value: &HostValue) -> Result<Self, PluginError> {
                match value {
                    HostValue::$variant(value) => Ok(value.clone()),
                    other => Err(unexpected($name, other)),
                }
            }
        }
    };
}

primitive!(bool, Bool, "a boolean");
primitive!(i32, I32, "an i32");
primitive!(i64, I64, "an i64");
primitive!(f64, F64, "an f64");
primitive!(String, String, "a string");

impl NativeValue for () {
    fn to_host(&self) -> HostValue {
        HostValue::Null
    }

    fn from_host(_value: &HostValue) -> Result<Self, PluginError> {
        Ok(())
    }
}

impl NativeValue for Vec<u8> {
    fn to_host(&self) -> HostValue {
        HostValue::Bytes(self.clone())
    }

    fn from_host(value: &HostValue) -> Result<Self, PluginError> {
        match value {
            HostValue::Bytes(bytes) => Ok(bytes.clone()),
            other => Err(unexpected("bytes", other)),
        }
    }
}

impl<T: NativeValue> NativeValue for Option<T> {
    fn to_host(&self) -> HostValue {
        self.as_ref().map_or(HostValue::Null, T::to_host)
    }

    fn from_host(value: &HostValue) -> Result<Self, PluginError> {
        match value {
            HostValue::Null => Ok(None),
            value => T::from_host(value).map(Some),
        }
    }
}

impl<T: NativeValue> NativeValue for Vec<T> {
    fn to_host(&self) -> HostValue {
        HostValue::List(self.iter().map(T::to_host).collect())
    }

    fn from_host(value: &HostValue) -> Result<Self, PluginError> {
        match value {
            HostValue::List(items) => items.iter().map(T::from_host).collect(),
            other => Err(unexpected("a list", other)),
        }
    }
}

impl<T: NativeValue> NativeValue for HashMap<String, T> {
    fn to_host(&self) -> HostValue {
        HostValue::Map(
            self.iter()
                .map(|(key, value)| (key.clone(), value.to_host()))
                .collect(),
        )
    }

    fn from_host(value: &HostValue) -> Result<Self, PluginError> {
        match value {
            HostValue::Map(entries) => entries
                .iter()
                .map(|(key, value)| Ok((key.clone(), T::from_host(value)?)))
                .collect(),
            other => Err(unexpected("a map", other)),
        }
    }
}
