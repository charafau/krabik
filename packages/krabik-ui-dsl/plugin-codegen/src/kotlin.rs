//! The Kotlin side of a plugin.
//!
//! Types are plain Kotlin: data classes whose fields Rust reads through JNI
//! (`@JvmField`, so a field is a field) and enum classes. Each API gets an
//! interface the plugin implements and a bridge object whose static methods
//! Rust calls with real Kotlin values.

use std::fmt::Write;

use crate::model::{Api, Field, Plugin, Ty, TypeDef, View};
use crate::names::{self, Names};

/// The generated Kotlin file of `plugin`.
pub fn generate(plugin: &Plugin, names: &Names) -> String {
    let mut out = String::new();
    out.push_str(crate::HEADER_SLASHES);
    out.push_str("@file:Suppress(\"unused\", \"RedundantSuppression\", \"ArrayInDataClass\")\n\n");
    let _ = writeln!(out, "package {}\n", names.package);
    out.push_str(
        "import android.content.Context\n\
         import dev.krabik.ui.KrabikNative\n\
         import dev.krabik.ui.KrabikNativeView\n\
         import dev.krabik.ui.KrabikPluginBinding\n\
         import dev.krabik.ui.KrabikPlugins\n\
         import dev.krabik.ui.KrabikResult\n\
         import dev.krabik.ui.KrabikStream\n\
         import dev.krabik.ui.KrabikViewEvents\n",
    );
    for ty in &plugin.types {
        out.push('\n');
        type_def(&mut out, ty);
    }
    for api in &plugin.apis {
        out.push('\n');
        api_interface(&mut out, plugin, api);
        out.push('\n');
        api_bridge(&mut out, api);
    }
    for view in &plugin.views {
        out.push('\n');
        view_interface(&mut out, plugin, view);
    }
    out
}

/// The name of the interface a plugin implements for view `view`.
pub fn view_interface_name(view: &View) -> String {
    if view.name.ends_with("View") {
        view.name.clone()
    } else {
        format!("{}View", view.name)
    }
}

fn docs(out: &mut String, indent: &str, lines: &[String]) {
    if lines.is_empty() {
        return;
    }
    let _ = writeln!(out, "{indent}/**");
    for line in lines {
        let line = line.replace("*/", "*&#47;");
        if line.is_empty() {
            let _ = writeln!(out, "{indent} *");
        } else {
            let _ = writeln!(out, "{indent} * {line}");
        }
    }
    let _ = writeln!(out, "{indent} */");
}

/// The Kotlin type of `ty`. Its JVM type is the one the Rust side passes
/// and reads: `Int` is `I`, `Int?` is `java.lang.Integer`, `List` is
/// `java.util.List`, and so on.
fn kotlin_type(ty: &Ty) -> String {
    match ty {
        Ty::Unit => "Unit".into(),
        Ty::Bool => "Boolean".into(),
        Ty::I32 => "Int".into(),
        Ty::I64 => "Long".into(),
        Ty::F64 => "Double".into(),
        Ty::String => "String".into(),
        Ty::Bytes => "ByteArray".into(),
        Ty::Vec(inner) => format!("List<{}>", kotlin_type(inner)),
        Ty::Option(inner) => format!("{}?", kotlin_type(inner)),
        Ty::Map(inner) => format!("Map<String, {}>", kotlin_type(inner)),
        Ty::Named(name) => name.clone(),
    }
}

fn type_def(out: &mut String, ty: &TypeDef) {
    match ty {
        TypeDef::Enum {
            name,
            docs: lines,
            variants,
        } => {
            docs(out, "", lines);
            out.push_str("@KrabikNative\n");
            let _ = writeln!(out, "enum class {name} {{");
            for variant in variants {
                docs(out, "    ", &variant.docs);
                let _ = writeln!(out, "    {},", variant.name);
            }
            out.push_str("}\n");
        }
        TypeDef::Struct {
            name,
            docs: lines,
            fields,
        } => {
            docs(out, "", lines);
            struct_class(out, name, fields);
        }
    }
}

/// A data class whose primary constructor takes the fields in order, as
/// Rust calls it.
fn struct_class(out: &mut String, name: &str, fields: &[Field]) {
    out.push_str("@KrabikNative\n");
    if fields.is_empty() {
        let _ = writeln!(out, "class {name}");
        return;
    }
    let _ = writeln!(out, "data class {name}(");
    for field in fields {
        docs(out, "    ", &field.docs);
        let _ = writeln!(
            out,
            "    @JvmField val {}: {},",
            names::member(&field.name),
            kotlin_type(&field.ty)
        );
    }
    out.push_str(")\n");
}

fn api_interface(out: &mut String, plugin: &Plugin, api: &Api) {
    let name = &api.name;
    let bridge = names::bridge(name);
    docs(out, "", &api.docs);
    let _ = writeln!(out, "interface {name} {{");
    for method in &api.methods {
        docs(out, "    ", &method.docs);
        let mut params: Vec<String> = method
            .params
            .iter()
            .map(|param| format!("{}: {}", names::member(&param.name), kotlin_type(&param.ty)))
            .collect();
        let returns = kotlin_type(&method.returns);
        if method.stream {
            params.push(format!("stream: KrabikStream<{returns}>"));
            let _ = writeln!(
                out,
                "    fun {}({}): () -> Unit\n",
                names::member(&method.name),
                params.join(", ")
            );
        } else {
            params.push(format!("result: KrabikResult<{returns}>"));
            let _ = writeln!(
                out,
                "    fun {}({})\n",
                names::member(&method.name),
                params.join(", ")
            );
        }
    }
    out.push_str("    companion object {\n");
    let _ = writeln!(
        out,
        "        /** The channel this API's calls travel on. */\n        const val CHANNEL = \"{}\"\n",
        plugin.api_channel(api)
    );
    out.push_str(
        "        /** Answers this API's calls with `api`. Call it from the plugin's `onAttach`. */\n",
    );
    let _ = writeln!(
        out,
        "        @JvmStatic\n        @Suppress(\"UNUSED_PARAMETER\")\n        fun setUp(binding: KrabikPluginBinding, api: {name}) {{\n            {bridge}.api = api\n        }}"
    );
    out.push_str("    }\n}\n");
}

/// The object Rust calls: one static method per call or stream, taking the
/// number Rust gave it and the arguments as Kotlin values.
fn api_bridge(out: &mut String, api: &Api) {
    let name = &api.name;
    let bridge = names::bridge(name);
    let _ = writeln!(
        out,
        "/** Called by Rust through JNI with the arguments of each call of [{name}]. */"
    );
    out.push_str("@KrabikNative\n");
    let _ = writeln!(out, "object {bridge} {{");
    let _ = writeln!(out, "    @Volatile\n    internal var api: {name}? = null");
    for method in &api.methods {
        let id = if method.stream { "stream" } else { "call" };
        let mut params = vec![format!("{id}: Long")];
        params.extend(
            method
                .params
                .iter()
                .map(|param| format!("{}: {}", names::member(&param.name), kotlin_type(&param.ty))),
        );
        let mut arguments: Vec<String> = method
            .params
            .iter()
            .map(|param| names::member(&param.name))
            .collect();
        let returns = kotlin_type(&method.returns);
        let (helper, last) = if method.stream {
            ("listen", format!("KrabikStream<{returns}>(stream)"))
        } else {
            ("call", format!("KrabikResult<{returns}>(call)"))
        };
        arguments.push(last);
        let _ = writeln!(
            out,
            "\n    @JvmStatic\n    fun {}({}) =\n        KrabikPlugins.{helper}({id}, {name}.CHANNEL, api) {{ it.{}({}) }}",
            names::member(&method.name),
            params.join(", "),
            names::member(&method.name),
            arguments.join(", ")
        );
    }
    out.push_str("}\n");
}

fn view_interface(out: &mut String, plugin: &Plugin, view: &View) {
    let interface = view_interface_name(view);
    let props = names::props(&view.name);
    let fields: Vec<Field> = view.props.iter().map(|(field, _)| field.clone()).collect();
    let _ = writeln!(out, "/** What Rust tells a [{interface}]. */");
    struct_class(out, &props, &fields);
    out.push('\n');
    docs(out, "", &view.docs);
    let _ = writeln!(out, "interface {interface} : KrabikNativeView {{");
    let _ = writeln!(
        out,
        "    /** Shows `props`: at first, and whenever Rust changes them. */\n    fun update(props: {props})\n"
    );
    let _ = writeln!(
        out,
        "    override fun updateNative(props: Any) {{\n        update(props as {props})\n    }}\n"
    );
    out.push_str("    /** What the view reports to Rust. */\n");
    out.push_str("    class Events(private val events: KrabikViewEvents) {\n");
    for event in &view.events {
        docs(out, "        ", &event.docs);
        let method = names::member(&event.name);
        if event.ty == Ty::Unit {
            let _ = writeln!(
                out,
                "        fun {method}() = events.emit(\"{}\", null)",
                event.name
            );
        } else {
            let _ = writeln!(
                out,
                "        fun {method}(value: {}) = events.emit(\"{}\", value)",
                kotlin_type(&event.ty),
                event.name,
            );
        }
    }
    out.push_str("    }\n\n    companion object {\n");
    let _ = writeln!(
        out,
        "        /** The name this view is registered under. */\n        const val NAME = \"{}\"\n",
        plugin.view_name(view)
    );
    out.push_str(
        "        /** Makes `factory` the source of these views. Call it from the plugin's `onAttach`. */\n",
    );
    let _ = writeln!(
        out,
        "        @JvmStatic\n        fun register(binding: KrabikPluginBinding, factory: (context: Context, events: Events) -> {interface}) {{"
    );
    out.push_str(
        "            binding.view(NAME) { context, events -> factory(context, Events(events)) }\n",
    );
    out.push_str("        }\n    }\n}\n");
}
