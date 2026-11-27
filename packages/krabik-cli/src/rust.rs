//! Rust support: the library crate of a project and the Rust toolchain.

use anyhow::{Context, Result, anyhow};

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::command_exists;
use crate::remove::remove_if_exists;

/// The Rust compilation targets that are installed.
///
/// The list is read once, so checking several targets does not run `rustup`
/// over and over again.
#[derive(Debug, Clone, Default)]
pub struct InstalledTargets {
    targets: Vec<String>,
}

impl InstalledTargets {
    /// Reads the installed targets from `rustup target list --installed`.
    pub fn read() -> Self {
        let output = Command::new("rustup")
            .args(["target", "list", "--installed"])
            .output();

        let installed = match output {
            Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).into_owned(),
            _ => String::new(),
        };

        Self::from_list(&installed)
    }

    /// Parses the output of `rustup target list --installed`.
    fn from_list(installed: &str) -> Self {
        Self {
            targets: installed
                .lines()
                .map(|line| line.trim().to_string())
                .filter(|line| !line.is_empty())
                .collect(),
        }
    }

    /// Whether the given target is installed.
    pub fn contains(&self, target: &str) -> bool {
        self.targets.iter().any(|installed| installed == target)
    }
}

/// Doctor check verifying the Rust toolchain is installed.
pub fn check_rust() -> bool {
    println!("[Rust]");
    let mut ok = true;

    ok &= crate::report_check(
        command_exists("cargo"),
        "cargo is installed",
        "cargo is not installed",
    );
    ok &= crate::report_check(
        command_exists("rustup"),
        "rustup is installed",
        "rustup is not installed",
    );

    ok
}

/// Writes the `rust-toolchain.toml` of a project.
///
/// The file declares the compilation targets the project needs, so rustup
/// installs them on the first build. The project therefore does not depend
/// on the machine it is built on being set up beforehand.
pub fn write_toolchain_file(root: &Path, targets: &[&str]) -> Result<()> {
    let mut targets = targets.to_vec();
    targets.sort_unstable();

    let target_list = targets
        .iter()
        .map(|target| format!("    \"{target}\","))
        .collect::<Vec<_>>()
        .join("\n");

    let content = format!(
        "# The toolchain and the compilation targets this project needs.\n\
         # Rustup installs them automatically on the first build.\n\
         [toolchain]\n\
         channel = \"stable\"\n\
         targets = [\n{target_list}\n]\n"
    );

    let path = root.join("rust-toolchain.toml");
    fs::write(&path, content).with_context(|| format!("failed to write {}", path.display()))?;

    Ok(())
}

/// Removes the Rust build artifacts.
pub fn clean_rust(_purge: bool) -> Result<()> {
    if !Path::new("rust/Cargo.toml").exists() {
        return Err(anyhow!(
            "no Rust sources found; run `clean` from the root of a generated project"
        ));
    }

    println!("Cargo:");
    remove_if_exists("rust/target")?;

    Ok(())
}

/// The name of the krabik-ui-dsl crate, as it appears in a manifest.
pub(crate) const DSL_CRATE: &str = "krabik-ui-dsl";

/// Finds the krabik-ui-dsl dependency in a `Cargo.toml` and returns how it is
/// declared: the value of `krabik-ui-dsl = ...`, or the body of the
/// `[dependencies.krabik-ui-dsl]` table.
pub(crate) fn dsl_dependency(cargo_toml: &str) -> Option<String> {
    let table = format!("dependencies.{DSL_CRATE}");

    let mut in_dependencies = false;
    let mut in_table = false;
    let mut body: Option<String> = None;

    for line in cargo_toml.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if let Some(section) = line.strip_prefix('[') {
            if in_table {
                break;
            }
            let section = section.split(']').next().unwrap_or("").trim();
            in_dependencies = section == "dependencies";
            in_table = section == table;
            if in_table {
                body = Some(String::new());
            }
            continue;
        }

        if in_table {
            let body = body.get_or_insert_with(String::new);
            body.push_str(line);
            body.push('\n');
        } else if in_dependencies
            && let Some((key, value)) = line.split_once('=')
            && key.trim().trim_matches('"') == DSL_CRATE
        {
            return Some(value.trim().to_string());
        }
    }

    body
}

/// Reads `./rust/Cargo.toml` and returns the sanitized Rust library name.
pub fn get_lib_name() -> Result<String> {
    let cargo_toml =
        fs::read_to_string("./rust/Cargo.toml").context("failed to read ./rust/Cargo.toml")?;
    parse_lib_name(&cargo_toml)
}

/// Parses the package name from a `Cargo.toml` string and converts hyphens to underscores.
fn parse_lib_name(cargo_toml: &str) -> Result<String> {
    cargo_toml
        .lines()
        .find_map(|line| {
            let line = line.trim();
            if line.starts_with("name =") || line.starts_with("name=") {
                line.split('=').nth(1).map(|s| s.trim().trim_matches('"'))
            } else {
                None
            }
        })
        .map(|name| name.replace('-', "_"))
        .ok_or_else(|| anyhow!("Could not find package name in Cargo.toml"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_installed_targets_contains() {
        let installed = "aarch64-apple-darwin\naarch64-linux-android\nx86_64-linux-android\n";
        let targets = InstalledTargets::from_list(installed);

        assert!(targets.contains("aarch64-linux-android"));
        assert!(targets.contains("x86_64-linux-android"));
        assert!(!targets.contains("i686-linux-android"));
        // must match the whole line, not a prefix
        assert!(!targets.contains("aarch64-linux"));
        assert!(!targets.contains(""));
    }

    #[test]
    fn test_installed_targets_empty_list() {
        let targets = InstalledTargets::from_list("");
        assert!(!targets.contains("aarch64-linux-android"));

        let targets = InstalledTargets::from_list("\n\n  \n");
        assert!(!targets.contains("aarch64-linux-android"));
    }

    #[test]
    fn test_installed_targets_ignores_surrounding_whitespace() {
        let targets = InstalledTargets::from_list("  aarch64-linux-android  \n");
        assert!(targets.contains("aarch64-linux-android"));
    }

    #[test]
    fn test_dsl_dependency_inline() {
        let toml = "[package]\nname = \"demo\"\n\n[dependencies]\n\
                    krabik-ui-dsl = { path = \"../dsl/rust\", features = [\"hot-reload\"] }\n\
                    jni = \"0.22\"\n";
        assert_eq!(
            dsl_dependency(toml).as_deref(),
            Some("{ path = \"../dsl/rust\", features = [\"hot-reload\"] }")
        );
    }

    #[test]
    fn test_dsl_dependency_table() {
        let toml = "[dependencies.krabik-ui-dsl]\npath = \"../dsl/rust\"\n\
                    features = [\"svg\"]\n\n[workspace]\n";
        assert_eq!(
            dsl_dependency(toml).as_deref(),
            Some("path = \"../dsl/rust\"\nfeatures = [\"svg\"]\n")
        );
    }

    #[test]
    fn test_dsl_dependency_missing() {
        // a plain library
        assert_eq!(
            dsl_dependency("[package]\nname = \"demo\"\n\n[dependencies]\nanyhow = \"1\"\n"),
            None
        );
        // only a comment, or another section, mentions the crate
        let toml = "[dependencies]\n# krabik-ui-dsl = \"1\"\njni = \"0.22\"\n\n\
                    [features]\nkrabik-ui-dsl = []\n";
        assert_eq!(dsl_dependency(toml), None);
    }

    #[test]
    fn test_parse_lib_name() {
        let cargo_toml = "[package]\nname = \"my-app\"\nversion = \"0.1.0\"\n";
        assert_eq!(parse_lib_name(cargo_toml).unwrap(), "my_app");
    }

    #[test]
    fn test_parse_lib_name_without_spaces() {
        let cargo_toml = "[package]\nname=\"demo\"\n";
        assert_eq!(parse_lib_name(cargo_toml).unwrap(), "demo");
    }

    #[test]
    fn test_parse_lib_name_missing() {
        assert!(parse_lib_name("[package]\nversion = \"0.1.0\"\n").is_err());
    }
}
