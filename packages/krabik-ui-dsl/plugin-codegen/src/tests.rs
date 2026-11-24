use std::path::Path;

use super::*;

/// An API that uses every kind of type the bridge carries.
const SAMPLE: &str = r#"
use std::collections::HashMap;

/// Everything the sample plugin offers.
#[krabik_ui_dsl::plugin(channel = "dev.example.sample")]
pub mod api {
    use std::collections::HashMap;

    /// A permission.
    pub enum Permission {
        /// The camera.
        Camera,
        Microphone,
    }

    /// One place.
    pub struct Place {
        pub name: String,
        /// Metres above the sea, when known.
        pub altitude: Option<f64>,
        pub tags: Vec<String>,
        pub scores: HashMap<String, i64>,
        pub visited: bool,
        pub rank: i32,
        pub nearby: Vec<Option<Permission>>,
        pub photo: Option<Vec<u8>>,
    }

    /// Calls into the sample.
    pub trait Sample {
        /// Asks for a permission.
        fn request(permission: Permission) -> bool;
        fn places(limit: i32, near: Option<Place>) -> Vec<Place>;
        fn forget();
        /// Every place the device passes.
        #[stream]
        fn passing(every_metres: f64) -> Place;
    }

    /// Stars.
    #[view]
    pub struct Rating {
        #[arg]
        pub value: f64,
        pub max: i32,
        /// The user picked a value.
        #[event]
        pub changed: f64,
        #[event]
        pub cleared: (),
    }
}
"#;

fn sample() -> Plugin {
    parse_source(SAMPLE).unwrap()
}

fn sample_names() -> Names {
    Names {
        package: "dev.example.sample".into(),
        namespace: "KrabikSample".into(),
    }
}

#[test]
fn the_model_reads_every_kind_of_item() {
    let plugin = sample();
    assert_eq!(plugin.channel, "dev.example.sample");
    assert_eq!(plugin.types.len(), 2);
    let api = &plugin.apis[0];
    assert_eq!(plugin.api_channel(api), "dev.example.sample.Sample");
    assert_eq!(api.methods.len(), 4);
    assert_eq!(
        api.methods[1].returns,
        Ty::Vec(Box::new(Ty::Named("Place".into())))
    );
    assert_eq!(api.methods[2].returns, Ty::Unit);
    assert!(api.methods[3].stream);
    let view = &plugin.views[0];
    assert_eq!(plugin.view_name(view), "dev.example.sample.Rating");
    assert_eq!(view.props.len(), 2);
    assert!(view.props[0].1, "value is a constructor argument");
    assert_eq!(view.events.len(), 2);
}

#[test]
fn unsupported_items_are_explained() {
    let errors = [
        ("pub enum E { A(i32) }", "cannot carry data"),
        ("pub struct S { pub a: u8 }", "unsupported plugin type"),
        (
            "pub struct S { pub a: HashMap<i32, String> }",
            "`String` keys",
        ),
        ("pub trait T { fn f(&self); }", "no `self`"),
        ("pub struct S { pub other: Missing }", "not declared"),
        ("pub fn f() {}", "holds structs"),
        (
            "pub trait T { fn f(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32, g: i32, h: i32, i: i32); }",
            "at most 8 parameters",
        ),
    ];
    for (item, expected) in errors {
        let source = format!("#[plugin(channel = \"c\")] mod api {{ {item} }}");
        let error = parse_source(&source).unwrap_err();
        assert!(error.contains(expected), "{item}: {error}");
    }
    assert!(
        parse_source("mod api {}")
            .unwrap_err()
            .contains("no module")
    );
    assert!(
        parse_source("#[plugin] mod api {}")
            .unwrap_err()
            .contains("expected attribute arguments")
    );
}

/// Compares `actual` with the golden file `name`, or rewrites it when
/// `UPDATE_GOLDEN` is set.
fn golden(name: &str, actual: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(name);
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("{} is missing; run with UPDATE_GOLDEN=1", path.display()));
    assert!(
        expected == actual,
        "{name} changed; review the difference and run with UPDATE_GOLDEN=1\n--- actual ---\n{actual}"
    );
}

#[test]
fn kotlin_matches_the_golden_file() {
    golden("Sample.kt", &kotlin::generate(&sample(), &sample_names()));
}

#[test]
fn swift_matches_the_golden_file() {
    golden("Sample.swift", &swift::generate(&sample(), &sample_names()));
}

#[test]
fn rust_matches_the_golden_file() {
    let file = syn::parse_file(SAMPLE).unwrap();
    let Item::Mod(module) = &file.items[1] else {
        panic!("expected the module")
    };
    let mut module = module.clone();
    let attribute = module.attrs.remove(1);
    let arguments = attribute.meta.require_list().unwrap().tokens.clone();
    let arguments = parse_arguments(arguments).unwrap();
    let expanded = expand_with(&arguments, module, &sample_names()).unwrap();
    let pretty = prettyplease::unparse(&syn::parse2(expanded).unwrap());
    golden("Sample.rs", &pretty);
}

#[test]
fn the_crate_metadata_is_read_from_the_manifest() {
    let manifest = r#"
        [package]
        name = "krabik-sample"
        version = "0.1.0"

        [package.metadata.krabik.plugin]
        android = { package = "dev.example.sample", plugin = "SamplePlugin" }
        ios = { plugin = "SamplePlugin", frameworks = ["CoreLocation"], info_plist = ["NSLocationWhenInUseUsageDescription"],
                packages = [{ name = "Lottie", url = "https://github.com/airbnb/lottie-spm", from = "4.5.0" }] }
    "#;
    let plugin = PluginCrate::from_manifest(Path::new("/p"), manifest)
        .unwrap()
        .unwrap();
    assert_eq!(plugin.namespace(), "KrabikSample");
    assert_eq!(plugin.metadata.api, "src/lib.rs");
    let android = plugin.metadata.android.unwrap();
    assert_eq!(
        (android.module.as_str(), android.plugin.as_str()),
        ("android", "SamplePlugin")
    );
    let ios = plugin.metadata.ios.unwrap();
    assert_eq!(ios.sources, "ios/Sources");
    assert_eq!(ios.packages[0].from.as_deref(), Some("4.5.0"));

    let not_a_plugin = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n";
    assert!(
        PluginCrate::from_manifest(Path::new("/a"), not_a_plugin)
            .unwrap()
            .is_none()
    );
}

#[test]
fn the_bridges_are_named_alike_on_every_side() {
    let plugin = sample();
    let names = sample_names();
    let api = &plugin.apis[0];
    assert_eq!(
        names.java_class(&names::bridge(&api.name)),
        "dev/example/sample/SampleBridge"
    );
    assert_eq!(
        names.objc_class(&names::bridge(&api.name)),
        "KrabikSample_SampleBridge"
    );
    assert_eq!(
        names::selector(&api.methods[0]),
        "request:permission:reply:"
    );
    assert_eq!(names::selector(&api.methods[2]), "forget:reply:");
    assert_eq!(
        names::selector(&api.methods[3]),
        "passing:everyMetres:events:"
    );
    assert_eq!(names::setter("every_metres"), "setEveryMetres:");
    let TypeDef::Struct { fields, .. } = &plugin.types[1] else {
        unreachable!()
    };
    assert_eq!(fields.last().unwrap().ty, Ty::Option(Box::new(Ty::Bytes)));
}

#[test]
fn the_crate_names_its_generated_code() {
    let manifest = "[package]\nname = \"krabik-sample\"\nversion = \"0.1.0\"\n\n[package.metadata.krabik.plugin]\nandroid = { package = \"dev.example.sample\", plugin = \"SamplePlugin\" }\n";
    let plugin = PluginCrate::from_manifest(Path::new("/p"), manifest)
        .unwrap()
        .unwrap();
    assert_eq!(plugin.names(), sample_names());
}

#[test]
fn names_change_case_for_each_language() {
    assert_eq!(camel("every_metres"), "everyMetres");
    assert_eq!(pascal("krabik-permissions"), "KrabikPermissions");
    assert_eq!(model::lower_first("Camera"), "camera");
}
