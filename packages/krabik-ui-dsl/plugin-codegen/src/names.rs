//! What the generated Kotlin and Swift declarations are called. The Rust
//! side calls them through JNI and the Objective-C runtime by these names,
//! so all three generators take them from here.

use crate::model::{Method, camel};

/// Where a plugin's generated code lives on each platform.
#[derive(Clone, Debug, PartialEq)]
pub struct Names {
    /// The Kotlin package, such as `dev.krabik.permissions`.
    pub package: String,
    /// The Swift enum the plugin's types are nested in, such as
    /// `KrabikPermissions`. It also prefixes the Objective-C names.
    pub namespace: String,
}

impl Names {
    /// The JNI name of the Kotlin class `simple`, such as
    /// `dev/krabik/permissions/Permission`.
    pub fn java_class(&self, simple: &str) -> String {
        format!("{}/{simple}", self.package.replace('.', "/"))
    }

    /// The Objective-C name of the Swift class `simple`, such as
    /// `KrabikPermissions_PermissionsBridge`.
    pub fn objc_class(&self, simple: &str) -> String {
        format!("{}_{simple}", self.namespace)
    }
}

/// The bridge of API `api`: the Kotlin object and the Swift class that
/// Rust calls.
pub fn bridge(api: &str) -> String {
    format!("{api}Bridge")
}

/// The properties of view `view`.
pub fn props(view: &str) -> String {
    format!("{view}Props")
}

/// The Swift class a struct crosses as: an `NSObject` with one property per
/// field.
pub fn objc_box(name: &str) -> String {
    format!("{name}Box")
}

/// The Kotlin and Swift name of a field, parameter or method.
pub fn member(name: &str) -> String {
    camel(name)
}

/// The Objective-C getter of field `field`.
pub fn getter(field: &str) -> String {
    member(field)
}

/// The Objective-C setter of field `field`, such as `setEveryMetres:`.
pub fn setter(field: &str) -> String {
    let name = member(field);
    let mut characters = name.chars();
    let first: String = characters
        .next()
        .into_iter()
        .flat_map(char::to_uppercase)
        .collect();
    format!("set{first}{}:", characters.as_str())
}

/// The Objective-C selector of a bridge method: the method's name for the
/// number of the call or stream, then each parameter, then the block that
/// answers, such as `request:permission:reply:`.
pub fn selector(method: &Method) -> String {
    let mut selector = format!("{}:", member(&method.name));
    for param in &method.params {
        selector.push_str(&member(&param.name));
        selector.push(':');
    }
    selector.push_str(if method.stream { "events:" } else { "reply:" });
    selector
}
