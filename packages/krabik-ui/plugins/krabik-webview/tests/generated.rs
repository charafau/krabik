/// Fails when `krabik plugin generate` was not run after the API changed.
#[test]
fn generated_files_are_current() {
    krabik_plugin_codegen::assert_current(env!("CARGO_MANIFEST_DIR"));
}
