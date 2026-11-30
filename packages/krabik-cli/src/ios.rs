//! iOS support: the toolchain, the simulators and the build.

use anyhow::{Context, Result, anyhow};

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::remove::remove_if_exists;
use crate::rust::InstalledTargets;
use crate::{check_mark, command_exists, report_check, run_command};

/// The Rust targets a project can be built for on iOS.
pub const IOS_TARGETS: [&str; 2] = ["aarch64-apple-ios", "aarch64-apple-ios-sim"];

/// The Rust target of the iOS simulator on Apple silicon.
pub(crate) const IOS_SIM_TARGET: &str = "aarch64-apple-ios-sim";
/// Adds required iOS Rust compilation targets via `rustup target add`.
pub fn install_ios_toolchain() -> Result<()> {
    let mut cmd = Command::new("rustup");
    cmd.args(["target", "add"]).args(IOS_TARGETS);
    run_command(&mut cmd, "rustup target add")
}

/// Doctor check verifying Xcode tools and required iOS targets are installed.
pub fn check_ios(targets: &InstalledTargets) -> bool {
    println!("[iOS]");
    let mut ok = true;

    ok &= report_check(
        command_exists("xcodebuild"),
        "xcode is installed",
        "xcode is not installed",
    );
    ok &= report_check(
        command_exists("xcodegen"),
        "xcodegen is installed",
        "xcodegen is not installed",
    );
    ok &= report_check(
        command_exists("xcrun"),
        "xcrun is installed",
        "xcrun is not installed",
    );
    for target in IOS_TARGETS {
        let installed = targets.contains(target);
        println!("{} target {target}", check_mark(installed));
        ok &= installed;
    }
    ok
}

/// Removes the iOS build artifacts.
pub fn clean_ios(_purge: bool) -> Result<()> {
    println!("\niOS:");

    remove_if_exists("ios/build")?;
    // remove_entries_with_extension(Path::new("ios"), "xcodeproj")?;

    Ok(())
}

/// iOS simulator information.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct IosDevice {
    /// The name of the simulator, e.g. `iPhone 16 Pro`.
    pub name: String,
    /// The unique identifier of the simulator.
    pub udid: String,
    /// The runtime of the simulator, e.g. `iOS 18.3`.
    pub runtime: Option<String>,
    /// The state of the simulator, e.g. `Booted` or `Shutdown`.
    pub state: String,
}

/// Lists available iOS simulators via `xcrun simctl list devices`.
/// If `all` is true, shutdown simulators are included alongside booted ones.
pub fn list_ios_devices(all: bool) {
    println!("Available iOS Devices:\n");

    let subcmd = if all { "available" } else { "booted" };
    let output = Command::new("xcrun")
        .args(["simctl", "list", "devices", subcmd])
        .output();

    let listing = match output {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).to_string(),
        Ok(out) => {
            eprintln!("xcrun simctl list failed ({})", out.status);
            return;
        }
        Err(e) => {
            eprintln!("failed to run xcrun simctl list: {e}");
            return;
        }
    };

    let devices = parse_ios_devices(&listing, all);
    println!("{}", format_ios_devices(&devices, all));
}

/// The available iOS simulators, booted and shut down, or none when
/// `simctl` cannot be run (on a machine without Xcode, for example).
pub(crate) fn simulators() -> Vec<IosDevice> {
    Command::new("xcrun")
        .args(["simctl", "list", "devices", "available"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| parse_ios_devices(&String::from_utf8_lossy(&output.stdout), true))
        .unwrap_or_default()
}

/// Parses device lines from `xcrun simctl list devices` output into a list of [`IosDevice`].
fn parse_ios_devices(listing: &str, all: bool) -> Vec<IosDevice> {
    let mut devices = Vec::new();
    let mut current_runtime = None;

    for line in listing.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("-- ") && trimmed.ends_with(" --") {
            let section = trimmed.trim_matches('-').trim();
            if !section.starts_with("Unavailable") {
                current_runtime = Some(section.to_string());
            } else {
                current_runtime = None;
            }
            continue;
        }

        let is_booted = trimmed.contains("(Booted)");
        let is_shutdown = trimmed.contains("(Shutdown)");

        if (is_booted || (all && is_shutdown))
            && let Some(udid) = find_udid(trimmed)
            && let Some((name, _)) = trimmed.split_once(&format!("({udid})"))
        {
            let state = if is_booted {
                "Booted".to_string()
            } else {
                "Shutdown".to_string()
            };

            devices.push(IosDevice {
                name: name.trim().to_string(),
                udid: udid.to_string(),
                runtime: current_runtime.clone(),
                state,
            });
        }
    }

    devices
}

/// Formats a slice of [`IosDevice`] into a user-friendly list string.
fn format_ios_devices(devices: &[IosDevice], all: bool) -> String {
    if devices.is_empty() {
        if all {
            return "  No iOS devices found".to_string();
        } else {
            return "  No online iOS devices found".to_string();
        }
    }

    devices
        .iter()
        .map(|d| match &d.runtime {
            Some(rt) => format!("  • {} ({}) [{rt}] ({})", d.name, d.udid, d.state),
            None => format!("  • {} ({}) ({})", d.name, d.udid, d.state),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Boots the specified iOS simulator (or the first available/booted one) and opens Simulator.app.
pub fn launch_ios_emulator(name: &str) -> Result<()> {
    println!("Launching iOS Simulator...\n");

    let udid = resolve_simulator(name)?;

    open_simulator_app();
    boot_simulator(&udid)?;

    Ok(())
}

/// Boots the simulator and waits until it is fully booted.
///
/// `simctl boot` only starts the boot, so an app installed right after it
/// would fail with "Invalid device state". `bootstatus -b` boots the device
/// if needed and returns once it is ready.
pub(crate) fn boot_simulator(udid: &str) -> Result<()> {
    let mut cmd = Command::new("xcrun");
    cmd.args(["simctl", "bootstatus", udid, "-b"]);
    run_command(&mut cmd, "xcrun simctl bootstatus")
}

/// Resolves the UDID of the simulator to work on.
///
/// Matches by name or UDID when `preferred` is given, otherwise the only
/// booted simulator is used, the user picks among several, or picks one to
/// boot when none is booted. See [`crate::device::choose`].
pub fn resolve_simulator_for(preferred: &str) -> Result<String> {
    crate::device::resolve(preferred, Some(crate::Platform::Ios)).map(|device| device.id)
}

/// Locates and opens macOS `Simulator.app`.
pub(crate) fn open_simulator_app() {
    let developer_dir = Command::new("xcode-select")
        .arg("-p")
        .output()
        .ok()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .unwrap_or_else(|| "/Applications/Xcode.app/Contents/Developer".to_string());

    let candidates = [
        format!("{developer_dir}/Applications/Simulator.app"),
        format!("{developer_dir}/../Applications/Simulator.app"),
        format!("{developer_dir}/Applications/DeviceHub.app"),
    ];

    for candidate in candidates {
        if Path::new(&candidate).exists() {
            let _ = Command::new("open").arg(candidate).status();
            return;
        }
    }
}

/// Resolves a simulator UDID matching `preferred` name/UDID, or picks an available simulator.
fn resolve_simulator(preferred: &str) -> Result<String> {
    let output = Command::new("xcrun")
        .args(["simctl", "list", "devices", "available"])
        .output()
        .context("failed to run xcrun simctl list")?;

    if !output.status.success() {
        return Err(anyhow!("xcrun simctl list failed ({})", output.status));
    }

    let listing = String::from_utf8_lossy(&output.stdout);
    parse_simulator_udid(&listing, preferred).ok_or_else(|| {
        if preferred.is_empty() {
            anyhow!("No available iOS simulator found")
        } else {
            anyhow!("No available iOS simulator found matching '{preferred}'")
        }
    })
}

/// Find a simulator UDID from `xcrun simctl list devices available` output.
/// Prefers a booted simulator, falling back to the first available one.
fn parse_simulator_udid(listing: &str, preferred: &str) -> Option<String> {
    let mut first = None;

    for line in listing.lines() {
        let line = line.trim();
        let Some(udid) = find_udid(line) else {
            continue;
        };
        let udid_pattern = format!("({udid})");
        let Some((name, _)) = line.split_once(&udid_pattern) else {
            continue;
        };
        let name = name.trim();

        if !preferred.is_empty() {
            if name == preferred || udid == preferred {
                return Some(udid.to_string());
            }
        } else if line.contains("(Booted)") {
            return Some(udid.to_string());
        } else if first.is_none() {
            first = Some(udid.to_string());
        }
    }

    first
}

/// Find a UDID-shaped token in the parenthesized parts of a simulator listing line.
fn find_udid(line: &str) -> Option<&str> {
    let mut remaining = line;

    while let Some(start) = remaining.find('(') {
        let after = &remaining[start + 1..];
        let Some(end) = after.find(')') else {
            break;
        };
        let token = &after[..end];
        if token.len() == 36 && token.contains('-') {
            return Some(token);
        }
        remaining = &after[end + 1..];
    }

    None
}

/// Reads `./ios/project.yml` and returns the configured project name.
fn get_project_name() -> Result<String> {
    let content =
        fs::read_to_string("./ios/project.yml").context("failed to read ./ios/project.yml")?;
    parse_project_name(&content)
        .ok_or_else(|| anyhow!("Could not find project name in project.yml"))
}

/// Extracts the project name from `project.yml` content.
fn parse_project_name(project_yml: &str) -> Option<String> {
    project_yml.lines().find_map(|line| {
        line.trim()
            .strip_prefix("name:")
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_string)
    })
}

/// Reads `./ios/project.yml` and returns the `PRODUCT_BUNDLE_IDENTIFIER`.
pub(crate) fn get_bundle_id() -> Result<String> {
    let content =
        fs::read_to_string("./ios/project.yml").context("failed to read ./ios/project.yml")?;
    parse_bundle_id(&content)
        .ok_or_else(|| anyhow!("Could not find PRODUCT_BUNDLE_IDENTIFIER in project.yml"))
}

/// Extracts the `PRODUCT_BUNDLE_IDENTIFIER` from `project.yml` content.
fn parse_bundle_id(project_yml: &str) -> Option<String> {
    project_yml.lines().find_map(|line| {
        line.trim()
            .strip_prefix("PRODUCT_BUNDLE_IDENTIFIER:")
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(str::to_string)
    })
}

/// Builds the app for the iOS simulator, then installs and launches it.
///
/// The Xcode project builds the Rust library in a build phase, so only the
/// plugins have to be linked before XcodeGen reads project.yml.
pub fn build_ios_debug(device: &str) -> Result<()> {
    println!("\nBuilding iOS...");

    let project = get_project_name()?;
    let bundle_id = get_bundle_id()?;
    let simulator = resolve_simulator_for(device)?;

    crate::plugin::sync(Path::new("."))?;

    println!("\nGenerating Xcode project...");
    let mut cmd = Command::new("xcodegen");
    cmd.arg("generate").current_dir("./ios");
    run_command(&mut cmd, "xcodegen generate")?;

    println!("\nBuilding iOS app...");
    let mut cmd = Command::new("xcodebuild");
    cmd.args([
        "-project",
        &format!("{project}.xcodeproj"),
        "-scheme",
        &project,
        "-sdk",
        "iphonesimulator",
        "-destination",
        &format!("platform=iOS Simulator,id={simulator}"),
        "-derivedDataPath",
        "build",
        "build",
    ]);
    cmd.current_dir("./ios");
    run_command(&mut cmd, "xcodebuild")?;

    open_simulator_app();
    // the simulator has to be fully booted before an app can be installed
    boot_simulator(&simulator)?;

    let app_path = format!("./ios/build/Build/Products/Debug-iphonesimulator/{project}.app");
    let mut cmd = Command::new("xcrun");
    cmd.args(["simctl", "install", &simulator, &app_path]);
    run_command(&mut cmd, "xcrun simctl install")?;

    let mut cmd = Command::new("xcrun");
    cmd.args(["simctl", "launch", &simulator, &bundle_id]);
    run_command(&mut cmd, "xcrun simctl launch")?;

    println!("\niOS build done.");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A `project.yml` like the one of a created app.
    const PROJECT_YML: &str = "name: Demo\noptions:\n  bundleIdPrefix: com.example\n\
                               targets:\n  Demo:\n    settings:\n      base:\n\
                               \x20       PRODUCT_BUNDLE_IDENTIFIER: com.example.demo\n";

    #[test]
    fn test_parse_project_name() {
        let yml = PROJECT_YML;
        assert_eq!(parse_project_name(yml).unwrap(), "Demo");
        assert!(parse_project_name("options:\n  bundleIdPrefix: com.example\n").is_none());
    }

    #[test]
    fn test_parse_bundle_id() {
        let yml = PROJECT_YML;
        assert_eq!(parse_bundle_id(yml).unwrap(), "com.example.demo");
        assert!(parse_bundle_id("options:\n  bundleIdPrefix: com.example\n").is_none());
    }

    const SIMULATOR_LISTING: &str = r#"
== Devices ==
-- iOS 18.3 --
    iPhone 16 Pro (5268B420-2975-4800-821D-4B2A2C19846D) (Shutdown)
    iPhone 16 (EC1AB375-83C3-4763-95FC-A48C0827B315) (Booted)
-- iOS 18.5 --
    iPad Pro 11-inch (M4) (00D863C7-98BB-4B4A-AC65-C6FFE209F0D9) (Shutdown)
"#;

    #[test]
    fn test_parse_simulator_udid_prefers_booted() {
        assert_eq!(
            parse_simulator_udid(SIMULATOR_LISTING, "").unwrap(),
            "EC1AB375-83C3-4763-95FC-A48C0827B315"
        );
    }

    #[test]
    fn test_parse_simulator_udid_falls_back_to_first() {
        let listing = SIMULATOR_LISTING.replace("(Booted)", "(Shutdown)");
        assert_eq!(
            parse_simulator_udid(&listing, "").unwrap(),
            "5268B420-2975-4800-821D-4B2A2C19846D"
        );
    }

    #[test]
    fn test_parse_simulator_udid_by_name_and_udid() {
        assert_eq!(
            parse_simulator_udid(SIMULATOR_LISTING, "iPhone 16 Pro").unwrap(),
            "5268B420-2975-4800-821D-4B2A2C19846D"
        );
        assert_eq!(
            parse_simulator_udid(SIMULATOR_LISTING, "00D863C7-98BB-4B4A-AC65-C6FFE209F0D9")
                .unwrap(),
            "00D863C7-98BB-4B4A-AC65-C6FFE209F0D9"
        );
    }

    #[test]
    fn test_parse_simulator_udid_missing() {
        assert!(parse_simulator_udid(SIMULATOR_LISTING, "Pixel").is_none());
        assert!(parse_simulator_udid("", "").is_none());
    }

    #[test]
    fn test_parse_ios_devices_booted_only() {
        let devices = parse_ios_devices(SIMULATOR_LISTING, false);
        assert_eq!(devices.len(), 1);
        assert_eq!(devices[0].name, "iPhone 16");
        assert_eq!(devices[0].udid, "EC1AB375-83C3-4763-95FC-A48C0827B315");
        assert_eq!(devices[0].runtime.as_deref(), Some("iOS 18.3"));
        assert_eq!(devices[0].state, "Booted");
    }

    #[test]
    fn test_parse_ios_devices_all() {
        let devices = parse_ios_devices(SIMULATOR_LISTING, true);
        assert_eq!(devices.len(), 3);
        assert_eq!(devices[0].name, "iPhone 16 Pro");
        assert_eq!(devices[0].state, "Shutdown");
        assert_eq!(devices[1].name, "iPhone 16");
        assert_eq!(devices[1].state, "Booted");
        assert_eq!(devices[2].name, "iPad Pro 11-inch (M4)");
        assert_eq!(devices[2].state, "Shutdown");
        assert_eq!(devices[2].runtime.as_deref(), Some("iOS 18.5"));
    }

    #[test]
    fn test_parse_ios_devices_none_booted() {
        let listing = SIMULATOR_LISTING.replace("(Booted)", "(Shutdown)");
        let devices = parse_ios_devices(&listing, false);
        assert!(devices.is_empty());
    }

    #[test]
    fn test_format_ios_devices() {
        let devices = vec![
            IosDevice {
                name: "iPhone 16".to_string(),
                udid: "EC1AB375-83C3-4763-95FC-A48C0827B315".to_string(),
                runtime: Some("iOS 18.3".to_string()),
                state: "Booted".to_string(),
            },
            IosDevice {
                name: "iPhone 16 Pro".to_string(),
                udid: "5268B420-2975-4800-821D-4B2A2C19846D".to_string(),
                runtime: Some("iOS 18.3".to_string()),
                state: "Shutdown".to_string(),
            },
        ];
        assert_eq!(
            format_ios_devices(&devices, true),
            "  • iPhone 16 (EC1AB375-83C3-4763-95FC-A48C0827B315) [iOS 18.3] (Booted)\n  • iPhone 16 Pro (5268B420-2975-4800-821D-4B2A2C19846D) [iOS 18.3] (Shutdown)"
        );

        assert_eq!(
            format_ios_devices(&[], false),
            "  No online iOS devices found"
        );
        assert_eq!(format_ios_devices(&[], true), "  No iOS devices found");
    }
}
