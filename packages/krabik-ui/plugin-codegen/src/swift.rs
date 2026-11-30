//! The Swift side of a plugin.
//!
//! Every plugin's Swift sources are compiled into the app's own module, so
//! the generated types live inside an enum named after the plugin, such as
//! `KrabikPermissions.Status`, and cannot collide with another plugin's.
//!
//! Rust reaches Swift through the Objective-C runtime: each API has a
//! bridge class whose class methods Rust sends with Objective-C values, and
//! each struct has a small `NSObject` subclass (`…Box`) that it crosses as.
//! The plugin itself only sees Swift structs and `@objc` enums.

use std::fmt::Write;

use crate::model::{Api, Field, Plugin, Ty, TypeDef, View, lower_first};
use crate::names::{self, Names};

/// The generated Swift file of `plugin`, inside the enum `names.namespace`.
pub fn generate(plugin: &Plugin, names: &Names) -> String {
    let namespace = &names.namespace;
    let mut out = String::new();
    out.push_str(crate::HEADER_SLASHES);
    out.push_str("import UIKit\n\n");
    let _ = writeln!(
        out,
        "/// The types, protocols and registration functions of the plugin on `{}`.",
        plugin.channel
    );
    let _ = writeln!(out, "enum {namespace} {{");
    for ty in &plugin.types {
        out.push('\n');
        type_def(&mut out, plugin, names, ty);
    }
    for api in &plugin.apis {
        out.push('\n');
        api_protocol(&mut out, plugin, names, api);
    }
    for view in &plugin.views {
        out.push('\n');
        view_protocol(&mut out, plugin, names, view);
    }
    out.push_str("}\n");
    out
}

/// The name of the protocol a plugin implements for view `view`.
pub fn view_protocol_name(view: &View) -> String {
    crate::kotlin::view_interface_name(view)
}

const KEYWORDS: &[&str] = &[
    "associatedtype",
    "class",
    "deinit",
    "enum",
    "extension",
    "func",
    "import",
    "init",
    "inout",
    "let",
    "operator",
    "protocol",
    "static",
    "struct",
    "subscript",
    "typealias",
    "var",
    "break",
    "case",
    "continue",
    "default",
    "defer",
    "do",
    "else",
    "fallthrough",
    "for",
    "guard",
    "if",
    "in",
    "repeat",
    "return",
    "switch",
    "where",
    "while",
    "as",
    "false",
    "is",
    "nil",
    "self",
    "Self",
    "super",
    "throw",
    "throws",
    "true",
    "try",
];

/// A Swift identifier, quoted when it is a keyword.
fn ident(name: &str) -> String {
    if KEYWORDS.contains(&name) {
        format!("`{name}`")
    } else {
        name.to_owned()
    }
}

fn docs(out: &mut String, indent: &str, lines: &[String]) {
    for line in lines {
        if line.is_empty() {
            let _ = writeln!(out, "{indent}///");
        } else {
            let _ = writeln!(out, "{indent}/// {line}");
        }
    }
}

/// The Swift name of a field, parameter or method.
fn member(name: &str) -> String {
    ident(&names::member(name))
}

fn swift_type(ty: &Ty) -> String {
    match ty {
        Ty::Unit => "Void".into(),
        Ty::Bool => "Bool".into(),
        Ty::I32 => "Int32".into(),
        Ty::I64 => "Int64".into(),
        Ty::F64 => "Double".into(),
        Ty::String => "String".into(),
        Ty::Bytes => "Data".into(),
        Ty::Vec(inner) => format!("[{}]", swift_type(inner)),
        Ty::Option(inner) => format!("{}?", swift_type(inner)),
        Ty::Map(inner) => format!("[String: {}]", swift_type(inner)),
        Ty::Named(name) => name.clone(),
    }
}

/// How a value of `ty` is passed as an argument or property: unboxed for
/// numbers, booleans and enums, as an object otherwise. Matches the
/// Rust side's `NativeValue::Objc`.
fn objc_type(plugin: &Plugin, ty: &Ty) -> String {
    match ty {
        Ty::Bool => "Bool".into(),
        Ty::I32 => "Int32".into(),
        Ty::I64 => "Int64".into(),
        Ty::F64 => "Double".into(),
        Ty::Named(name) if plugin.is_enum(name) => "Int32".into(),
        _ => "AnyObject?".into(),
    }
}

/// The initial value of a property of `objc_type`.
fn objc_default(plugin: &Plugin, ty: &Ty) -> &'static str {
    match ty {
        Ty::Bool => " = false",
        Ty::I32 | Ty::I64 | Ty::F64 => " = 0",
        Ty::Named(name) if plugin.is_enum(name) => " = 0",
        _ => "",
    }
}

/// Reads `value`, of `objc_type(ty)`, as a `ty`. It throws.
fn from_objc(plugin: &Plugin, value: &str, ty: &Ty) -> String {
    match ty {
        Ty::Bool | Ty::I32 | Ty::I64 | Ty::F64 => value.into(),
        Ty::Named(name) if plugin.is_enum(name) => {
            format!("try KrabikNative.enumCase({value}, {name}.self)")
        }
        _ => decode(plugin, value, ty, 0),
    }
}

/// Turns `value`, a `ty`, into `objc_type(ty)`.
fn to_objc(plugin: &Plugin, value: &str, ty: &Ty) -> String {
    match ty {
        Ty::Bool | Ty::I32 | Ty::I64 | Ty::F64 => value.into(),
        Ty::Named(name) if plugin.is_enum(name) => format!("{value}.rawValue"),
        _ => encode(plugin, value, ty, 0),
    }
}

/// An expression that turns `value` into an object for Rust, or `nil`.
fn encode(plugin: &Plugin, value: &str, ty: &Ty, depth: usize) -> String {
    let v = format!("v{depth}");
    match ty {
        Ty::Unit => "nil".into(),
        Ty::Bool | Ty::I32 | Ty::I64 | Ty::F64 => format!("NSNumber(value: {value})"),
        Ty::String => format!("{value} as NSString"),
        Ty::Bytes => format!("{value} as NSData"),
        Ty::Vec(inner) => format!(
            "KrabikNative.array({value}.map {{ ({v}) -> AnyObject? in {} }})",
            encode(plugin, &v, inner, depth + 1)
        ),
        Ty::Option(inner) => format!(
            "{value}.flatMap {{ ({v}) -> AnyObject? in {} }}",
            encode(plugin, &v, inner, depth + 1)
        ),
        Ty::Map(inner) => format!(
            "KrabikNative.dictionary({value}.mapValues {{ ({v}) -> AnyObject? in {} }})",
            encode(plugin, &v, inner, depth + 1)
        ),
        Ty::Named(name) if plugin.is_enum(name) => format!("NSNumber(value: {value}.rawValue)"),
        Ty::Named(_) => format!("{value}.native"),
    }
}

/// An expression that reads a `ty` from `value`, an `AnyObject?`. It throws.
fn decode(plugin: &Plugin, value: &str, ty: &Ty, depth: usize) -> String {
    let v = format!("v{depth}");
    match ty {
        Ty::Unit => "()".into(),
        Ty::Bool => format!("try KrabikNative.bool({value})"),
        Ty::I32 => format!("try KrabikNative.int32({value})"),
        Ty::I64 => format!("try KrabikNative.int64({value})"),
        Ty::F64 => format!("try KrabikNative.double({value})"),
        Ty::String => format!("try KrabikNative.string({value})"),
        Ty::Bytes => format!("try KrabikNative.data({value})"),
        Ty::Vec(inner) => format!(
            "try KrabikNative.array({value}).map {{ {v} in {} }}",
            decode(plugin, &v, inner, depth + 1)
        ),
        Ty::Option(inner) => format!(
            "try KrabikNative.optional({value}) {{ {v} in {} }}",
            decode(plugin, &v, inner, depth + 1)
        ),
        Ty::Map(inner) => format!(
            "try KrabikNative.dictionary({value}).mapValues {{ {v} in {} }}",
            decode(plugin, &v, inner, depth + 1)
        ),
        Ty::Named(name) if plugin.is_enum(name) => {
            format!("try KrabikNative.enumCase(KrabikNative.int32({value}), {name}.self)")
        }
        Ty::Named(name) => format!("try {name}(native: {value})"),
    }
}

fn type_def(out: &mut String, plugin: &Plugin, names: &Names, ty: &TypeDef) {
    match ty {
        TypeDef::Enum {
            name,
            docs: lines,
            variants,
        } => {
            docs(out, "    ", lines);
            let _ = writeln!(out, "    @objc enum {name}: Int32, CaseIterable {{");
            for (index, variant) in variants.iter().enumerate() {
                docs(out, "        ", &variant.docs);
                let _ = writeln!(
                    out,
                    "        case {} = {index}",
                    ident(&lower_first(&variant.name)),
                );
            }
            out.push_str("    }\n");
        }
        TypeDef::Struct {
            name,
            docs: lines,
            fields,
        } => {
            docs(out, "    ", lines);
            struct_type(out, plugin, names, name, fields);
        }
    }
}

/// A Swift struct, and the `NSObject` subclass it crosses to Rust as.
fn struct_type(out: &mut String, plugin: &Plugin, names: &Names, name: &str, fields: &[Field]) {
    let boxed = names::objc_box(name);
    let _ = writeln!(out, "    struct {name} {{");
    for field in fields {
        docs(out, "        ", &field.docs);
        let _ = writeln!(
            out,
            "        var {}: {}",
            member(&field.name),
            swift_type(&field.ty)
        );
    }
    if !fields.is_empty() {
        out.push('\n');
    }
    let params: Vec<String> = fields
        .iter()
        .map(|field| format!("{}: {}", member(&field.name), swift_type(&field.ty)))
        .collect();
    let _ = writeln!(out, "        init({}) {{", params.join(", "));
    for field in fields {
        let field = member(&field.name);
        let _ = writeln!(out, "            self.{field} = {field}");
    }
    out.push_str("        }\n\n");
    let _ = writeln!(
        out,
        "        /// Reads the `{boxed}` Rust sent.\n        init(native value: AnyObject?) throws {{"
    );
    let _ = writeln!(
        out,
        "            {}let box = try KrabikNative.object(value, {boxed}.self)",
        if fields.is_empty() {
            "_ = box\n            "
        } else {
            ""
        }
    );
    let arguments: Vec<String> = fields
        .iter()
        .map(|field| {
            format!(
                "{}: {}",
                member(&field.name),
                from_objc(plugin, &format!("box.{}", member(&field.name)), &field.ty)
            )
        })
        .collect();
    let _ = writeln!(out, "            self.init({})", arguments.join(", "));
    out.push_str("        }\n\n");
    let _ = writeln!(
        out,
        "        /// The `{boxed}` Rust reads.\n        var native: AnyObject {{\n            let box = {boxed}()"
    );
    for field in fields {
        let field_name = member(&field.name);
        let _ = writeln!(
            out,
            "            box.{field_name} = {}",
            to_objc(plugin, &field_name, &field.ty)
        );
    }
    out.push_str("            return box\n        }\n    }\n\n");
    let _ = writeln!(
        out,
        "    /// How a `{name}` crosses to Rust: Rust makes and reads it through its properties."
    );
    let _ = writeln!(
        out,
        "    @objc({}) final class {boxed}: NSObject {{",
        names.objc_class(&boxed)
    );
    for field in fields {
        let _ = writeln!(
            out,
            "        @objc var {}: {}{}",
            member(&field.name),
            objc_type(plugin, &field.ty),
            objc_default(plugin, &field.ty)
        );
    }
    out.push_str("    }\n");
}

fn api_protocol(out: &mut String, plugin: &Plugin, names: &Names, api: &Api) {
    let name = &api.name;
    let bridge = names::bridge(name);
    let channel = plugin.api_channel(api);
    docs(out, "    ", &api.docs);
    let _ = writeln!(out, "    protocol {name}: AnyObject {{");
    for method in &api.methods {
        docs(out, "        ", &method.docs);
        let mut params: Vec<String> = method
            .params
            .iter()
            .map(|param| format!("{}: {}", member(&param.name), swift_type(&param.ty)))
            .collect();
        let returns = swift_type(&method.returns);
        if method.stream {
            params.push(format!("stream: KrabikStream<{returns}>"));
            let _ = writeln!(
                out,
                "        func {}({}) -> () -> Void",
                member(&method.name),
                params.join(", ")
            );
        } else {
            params.push(format!("result: KrabikResult<{returns}>"));
            let _ = writeln!(
                out,
                "        func {}({})",
                member(&method.name),
                params.join(", ")
            );
        }
    }
    out.push_str("    }\n\n");
    let label = lower_first(name);
    let _ = writeln!(
        out,
        "    /// Answers the calls of `{name}` with `api`. Call it from the plugin's `onAttach`.\n    static func setUp(_ binding: KrabikPluginBinding, {label} api: any {name}) {{\n        {bridge}.api = api\n    }}\n"
    );
    let _ = writeln!(
        out,
        "    /// Called by Rust through the Objective-C runtime with the arguments of each call of `{name}`."
    );
    let _ = writeln!(
        out,
        "    @objc({}) final class {bridge}: NSObject {{\n        fileprivate static var api: (any {name})?",
        names.objc_class(&bridge)
    );
    for method in &api.methods {
        let id = if method.stream { "stream" } else { "call" };
        let mut params = vec![format!("_ {id}: Int64")];
        params.extend(
            method
                .params
                .iter()
                .map(|param| format!("{}: {}", member(&param.name), objc_type(plugin, &param.ty))),
        );
        let returns = swift_type(&method.returns);
        let encode_value = encode(plugin, "value", &method.returns, 0);
        let value_name = if method.returns == Ty::Unit {
            "_"
        } else {
            "value"
        };
        let mut arguments: Vec<String> = method
            .params
            .iter()
            .map(|param| {
                format!(
                    "{}: {}",
                    member(&param.name),
                    from_objc(plugin, &member(&param.name), &param.ty)
                )
            })
            .collect();
        out.push('\n');
        if method.stream {
            params.push("events: @escaping KrabikEventBlock".into());
            arguments.push(format!(
                "stream: KrabikStream<{returns}>(stream, events, encode: {{ ({value_name}: {returns}) -> AnyObject? in {encode_value} }})"
            ));
            let _ = writeln!(
                out,
                "        @objc({})\n        static func {}({}) {{\n            KrabikPlugins.listen(stream, \"{channel}\", api, events) {{ api in\n                api.{}({})\n            }}\n        }}",
                names::selector(method),
                member(&method.name),
                params.join(", "),
                member(&method.name),
                arguments.join(", ")
            );
        } else {
            params.push("reply: @escaping KrabikReplyBlock".into());
            arguments.push(format!(
                "result: KrabikResult<{returns}>(reply, encode: {{ ({value_name}: {returns}) -> AnyObject? in {encode_value} }})"
            ));
            let _ = writeln!(
                out,
                "        @objc({})\n        static func {}({}) {{\n            KrabikPlugins.call(\"{channel}\", api, reply) {{ api in\n                api.{}({})\n            }}\n        }}",
                names::selector(method),
                member(&method.name),
                params.join(", "),
                member(&method.name),
                arguments.join(", ")
            );
        }
    }
    out.push_str("    }\n");
}

fn view_protocol(out: &mut String, plugin: &Plugin, names: &Names, view: &View) {
    let protocol = view_protocol_name(view);
    let props = names::props(&view.name);
    let events = format!("{}Events", view.name);
    let fields: Vec<Field> = view.props.iter().map(|(field, _)| field.clone()).collect();
    let _ = writeln!(out, "    /// What Rust tells a `{protocol}`.");
    struct_type(out, plugin, names, &props, &fields);
    out.push('\n');
    docs(out, "    ", &view.docs);
    let _ = writeln!(
        out,
        "    protocol {protocol}: AnyObject {{\n        var view: UIView {{ get }}\n        /// Shows `props`: at first, and whenever Rust changes them.\n        func update(_ props: {props})\n    }}\n"
    );
    let _ = writeln!(
        out,
        "    /// What a `{protocol}` reports to Rust.\n    final class {events} {{\n        private let emit: (String, AnyObject?) -> Void\n\n        init(_ emit: @escaping (String, AnyObject?) -> Void) {{\n            self.emit = emit\n        }}"
    );
    for event in &view.events {
        out.push('\n');
        docs(out, "        ", &event.docs);
        let method = member(&event.name);
        if event.ty == Ty::Unit {
            let _ = writeln!(
                out,
                "        func {method}() {{\n            emit(\"{}\", nil)\n        }}",
                event.name
            );
        } else {
            let _ = writeln!(
                out,
                "        func {method}(_ value: {}) {{\n            emit(\"{}\", {})\n        }}",
                swift_type(&event.ty),
                event.name,
                encode(plugin, "value", &event.ty, 0)
            );
        }
    }
    out.push_str("    }\n\n");
    let label = lower_first(&view.name);
    let _ = writeln!(
        out,
        "    /// Makes `factory` the source of `{}` views. Call it from the plugin's `onAttach`.\n    static func register(_ binding: KrabikPluginBinding, {label} factory: @escaping ({events}) -> any {protocol}) {{\n        binding.view(\"{}\") {{ emit in {}Adapter(factory({events}(emit))) }}\n    }}\n",
        view.name,
        plugin.view_name(view),
        view.name
    );
    let _ = writeln!(
        out,
        "    private final class {name}Adapter: KrabikNativeView {{\n        private let content: any {protocol}\n\n        init(_ content: any {protocol}) {{\n            self.content = content\n        }}\n\n        var view: UIView {{ content.view }}\n\n        func updateNative(_ props: AnyObject?) {{\n            do {{\n                content.update(try {props}(native: props))\n            }} catch {{\n                NSLog(\"krabik: {name} received properties it cannot read: %@\", \"\\(error)\")\n            }}\n        }}\n    }}",
        name = view.name
    );
}
