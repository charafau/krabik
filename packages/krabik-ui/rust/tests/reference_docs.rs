//! Every widget has a section in the widget reference, `docs/reference/`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The widgets defined under `src/widgets`: the builders `#[derive(Widget)]`
/// names (`#[widget(name = Slider, ...)]`) and the hand-written ones
/// (`pub struct Avatar<M = ()>`, `pub struct List<T, M = ()>`).
fn widgets(dir: &Path) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for entry in fs::read_dir(dir).expect("src/widgets") {
        let path = entry.expect("an entry").path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = fs::read_to_string(&path).expect("a widget file");
        for (index, _) in source.match_indices("name = ") {
            // Only the `name` of a `#[widget(...)]` attribute starts with a capital.
            let before = &source[..index];
            if !before[before.rfind("#[").unwrap_or(0)..].starts_with("#[widget(") {
                continue;
            }
            names.insert(identifier(&source[index + "name = ".len()..]));
        }
        for line in source.lines() {
            let Some(rest) = line.strip_prefix("pub struct ") else {
                continue;
            };
            let name = identifier(rest);
            let generics = &rest[name.len()..];
            if generics.starts_with('<') && generics.contains("M = ()") {
                names.insert(name);
            }
        }
    }
    names.retain(|name| name.starts_with(|c: char| c.is_ascii_uppercase()));
    names
}

fn identifier(text: &str) -> String {
    text.chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect()
}

/// The `## Heading`s of every page of the reference.
fn sections(dir: &Path) -> BTreeSet<String> {
    let mut headings = BTreeSet::new();
    for entry in fs::read_dir(dir).expect("docs/reference") {
        let path = entry.expect("an entry").path();
        if path.extension().is_some_and(|ext| ext == "md") {
            let page = fs::read_to_string(&path).expect("a reference page");
            headings.extend(
                page.lines()
                    .filter_map(|line| line.strip_prefix("## "))
                    .map(|heading| heading.trim().to_owned()),
            );
        }
    }
    headings
}

#[test]
fn every_widget_has_a_section_in_the_reference() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let widgets = widgets(&root.join("src/widgets"));
    let sections = sections(&root.join("../docs/reference"));
    // Guards against the scan finding nothing at all.
    assert!(widgets.contains("Slider") && widgets.contains("List"));
    let missing: Vec<_> = widgets.difference(&sections).collect();
    assert!(
        missing.is_empty(),
        "these widgets have no `## Name` section under docs/reference: {missing:?}"
    );
}
