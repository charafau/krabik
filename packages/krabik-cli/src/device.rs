//! Chooses the device `krabik run` and `krabik watch` work on.
//!
//! A running device is used when it is the only one. With several, the user
//! picks one from a list; with none, the user picks an emulator or simulator
//! to boot. Outside a terminal nobody can pick, so those cases are errors
//! that say what to pass instead.
//!
//! The rules are in [`choose`], which does no I/O and talks to the user only
//! through [`Pick`], so they can be tested with fakes. [`resolve`] gathers
//! the devices from `adb` and `simctl` and boots the chosen one.

use std::cmp::Ordering;
use std::process::Command;
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow};
use inquire::Select;
use inquire::error::InquireError;
use inquire::ui::RenderConfig;

use crate::{Platform, android, ios};

/// The last entry of the short list of bootable devices: it shows every iOS
/// simulator instead of only those of the newest runtime.
const MORE_SIMULATORS: &str = "More iOS simulators…";

/// How long a booting Android emulator may take to come up.
const ANDROID_BOOT_TIMEOUT: Duration = Duration::from_secs(180);

/// An emulator, simulator or connected device an app can run on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    /// The platform of the device.
    pub platform: Platform,
    /// The name shown to the user: the AVD or model name, or the simulator
    /// name.
    pub name: String,
    /// What the platform tools address it by: the adb serial or the
    /// simulator UDID. For an Android emulator that is not running yet, the
    /// AVD name, since it has no serial until it boots.
    pub id: String,
    /// The runtime of a simulator, e.g. `iOS 27.2`.
    pub runtime: Option<String>,
    /// Whether it is running.
    pub running: bool,
}

impl Device {
    /// Whether `wanted` names this device, by name or by serial or UDID.
    fn is(&self, wanted: &str) -> bool {
        self.name == wanted || self.id == wanted
    }

    /// What the platform column of the list shows.
    fn kind(&self) -> String {
        match self.platform {
            Platform::Android => "Android".to_owned(),
            Platform::Ios => self.runtime.clone().unwrap_or_else(|| "iOS".to_owned()),
        }
    }
}

/// A way to let the user pick one of several options.
pub trait Pick {
    /// Shows `options` under `prompt` and returns the index of the chosen
    /// one.
    fn pick(&mut self, prompt: &str, options: &[String]) -> Result<usize>;
}

/// Picks in the terminal from a list the arrow keys move through and typing
/// filters.
pub struct Terminal;

impl Pick for Terminal {
    fn pick(&mut self, prompt: &str, options: &[String]) -> Result<usize> {
        let render = if crate::colors_enabled() {
            RenderConfig::default_colored()
        } else {
            RenderConfig::empty()
        };
        Select::new(prompt, options.to_vec())
            .with_page_size(10)
            .with_render_config(render)
            .raw_prompt()
            .map(|chosen| chosen.index)
            .map_err(|error| match error {
                InquireError::OperationCanceled | InquireError::OperationInterrupted => {
                    anyhow!("cancelled")
                }
                other => anyhow!("failed to read the choice: {other}"),
            })
    }
}

/// Chooses the device to work on.
///
/// * `wanted`, when not empty, names the device; a running one is preferred
///   over one that has to be booted.
/// * Otherwise the only running device is used, the user picks among
///   several, and with none the user picks one to boot.
///
/// `platform` limits the candidates. `bootable` lists the devices that are
/// not running; it is only called when they are needed, because asking the
/// Android tools for their emulators is slow. A returned device that is not
/// `running` has to be booted.
pub fn choose(
    wanted: &str,
    platform: Option<Platform>,
    running: Vec<Device>,
    bootable: impl FnOnce() -> Vec<Device>,
    interactive: bool,
    pick: &mut impl Pick,
) -> Result<Device> {
    let fits = |device: &Device| platform.is_none_or(|platform| device.platform == platform);
    let running: Vec<Device> = running.into_iter().filter(fits).collect();

    if !wanted.is_empty() {
        if let Some(device) = running.iter().find(|device| device.is(wanted)) {
            return Ok(device.clone());
        }
        let bootable: Vec<Device> = bootable().into_iter().filter(fits).collect();
        if let Some(device) = bootable.iter().find(|device| device.is(wanted)) {
            return Ok(device.clone());
        }
        let known: Vec<&str> = running
            .iter()
            .chain(&bootable)
            .map(|device| device.name.as_str())
            .collect();
        return Err(anyhow!(
            "no device named {wanted:?}; known devices: {}",
            if known.is_empty() {
                "none".to_owned()
            } else {
                known.join(", ")
            }
        ));
    }

    match running.len() {
        1 => return Ok(running[0].clone()),
        0 => {}
        _ if interactive => {
            let index = pick.pick("Run on:", &labels(&running))?;
            return Ok(running[index].clone());
        }
        _ => {
            return Err(anyhow!(
                "several devices are running: {}; pass one, e.g. `krabik run {}`",
                names(&running),
                running[0].name
            ));
        }
    }

    let bootable: Vec<Device> = bootable().into_iter().filter(fits).collect();
    if bootable.is_empty() {
        return Err(anyhow!(
            "no device is running and none can be booted; create an emulator in Android Studio \
             or a simulator in Xcode"
        ));
    }
    if !interactive {
        return Err(anyhow!(
            "no device is running; start one with `krabik launch <name>`, e.g. one of: {}",
            names(&bootable)
        ));
    }

    // The short list: every Android emulator, but only the simulators of the
    // newest iOS, since every runtime has a dozen of them.
    let newest = newest_runtime_only(&bootable);
    let short: Vec<Device> = bootable
        .iter()
        .filter(|device| device.platform == Platform::Android || newest.contains(device))
        .cloned()
        .collect();
    let hidden = short.len() < bootable.len();
    let mut options = labels(&short);
    if hidden {
        options.push(MORE_SIMULATORS.to_owned());
    }
    let index = pick.pick("Nothing is running. Boot:", &options)?;
    if index < short.len() {
        return Ok(short[index].clone());
    }
    let index = pick.pick("Boot:", &labels(&bootable))?;
    Ok(bootable[index].clone())
}

/// The iOS simulators of the newest runtime, by version number, so that
/// `iOS 27.10` is newer than `iOS 27.2`.
pub fn newest_runtime_only(devices: &[Device]) -> Vec<Device> {
    let newest = devices
        .iter()
        .filter(|device| device.platform == Platform::Ios)
        .filter_map(|device| device.runtime.as_deref())
        .max_by(|a, b| compare_versions(a, b));
    devices
        .iter()
        .filter(|device| device.platform == Platform::Ios && device.runtime.as_deref() == newest)
        .cloned()
        .collect()
}

/// Compares two runtime names like `iOS 27.2` by their version numbers.
fn compare_versions(a: &str, b: &str) -> Ordering {
    let numbers = |runtime: &str| -> Vec<u32> {
        runtime
            .rsplit(' ')
            .next()
            .unwrap_or_default()
            .split('.')
            .filter_map(|part| part.parse().ok())
            .collect()
    };
    numbers(a).cmp(&numbers(b))
}

/// One line per device, in aligned columns: name, platform, serial of a
/// connected Android device, and whether it is running.
fn labels(devices: &[Device]) -> Vec<String> {
    let name_width = devices.iter().map(|d| d.name.len()).max().unwrap_or(0);
    let kind_width = devices.iter().map(|d| d.kind().len()).max().unwrap_or(0);
    devices
        .iter()
        .map(|device| {
            let serial = if device.platform == Platform::Android && device.running {
                device.id.as_str()
            } else {
                ""
            };
            let state = if device.running { "running" } else { "" };
            format!(
                "{:name_width$}  {:kind_width$}  {serial:16}  {state}",
                device.name,
                device.kind()
            )
            .trim_end()
            .to_owned()
        })
        .collect()
}

/// The names of the devices, for an error message.
fn names(devices: &[Device]) -> String {
    devices
        .iter()
        .map(|device| device.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Chooses the device to work on, from the devices of this machine, and
/// boots it when it is not running yet.
///
/// See [`choose`] for the rules. `platform` limits the candidates.
pub fn resolve(wanted: &str, platform: Option<Platform>) -> Result<Device> {
    let wants = |p: Platform| platform.is_none_or(|platform| platform == p);
    let mut running = Vec::new();
    if wants(Platform::Android) {
        running.extend(android_devices(true));
    }
    if wants(Platform::Ios) {
        running.extend(ios_devices(true));
    }
    let bootable = || {
        let mut bootable = Vec::new();
        if wants(Platform::Android) {
            bootable.extend(android_devices(false));
        }
        if wants(Platform::Ios) {
            bootable.extend(ios_devices(false));
        }
        bootable
    };

    let device = choose(
        wanted,
        platform,
        running,
        bootable,
        crate::prompt::interactive(),
        &mut Terminal,
    )?;
    if device.running {
        return Ok(device);
    }
    boot(device)
}

/// The Android devices that are online (`running`), or the emulators that
/// exist but are not running.
fn android_devices(running: bool) -> Vec<Device> {
    let online: Vec<Device> = android::online_devices()
        .into_iter()
        .filter(|device| device.state == "online")
        .map(|device| Device {
            platform: Platform::Android,
            id: device.id.clone().unwrap_or_else(|| device.name.clone()),
            name: device.name,
            runtime: None,
            running: true,
        })
        .collect();
    if running {
        return online;
    }
    android::emulator_names()
        .into_iter()
        .filter(|avd| !online.iter().any(|device| &device.name == avd))
        .map(|avd| Device {
            platform: Platform::Android,
            name: avd.clone(),
            id: avd,
            runtime: None,
            running: false,
        })
        .collect()
}

/// The iOS simulators that are booted (`running`), or shut down. Simulators
/// of other runtimes, such as watchOS, cannot run an iOS app and are left
/// out.
fn ios_devices(running: bool) -> Vec<Device> {
    ios::simulators()
        .into_iter()
        .filter(|sim| {
            sim.runtime
                .as_deref()
                .is_some_and(|rt| rt.starts_with("iOS"))
        })
        .filter(|sim| (sim.state == "Booted") == running)
        .map(|sim| Device {
            platform: Platform::Ios,
            name: sim.name,
            id: sim.udid,
            runtime: sim.runtime,
            running,
        })
        .collect()
}

/// Boots the device and returns it as running, with the serial an Android
/// emulator got when it started.
fn boot(device: Device) -> Result<Device> {
    println!("Booting {}...", device.name);
    match device.platform {
        Platform::Ios => {
            ios::open_simulator_app();
            ios::boot_simulator(&device.id)?;
            Ok(Device {
                running: true,
                ..device
            })
        }
        Platform::Android => {
            android::launch_android_emulator(&device.name)?;
            let serial = wait_for_android(&device.name)?;
            Ok(Device {
                id: serial,
                running: true,
                ..device
            })
        }
    }
}

/// Waits until the emulator of the AVD `name` is online and has finished
/// booting, and returns its serial.
fn wait_for_android(name: &str) -> Result<String> {
    let started = Instant::now();
    while started.elapsed() < ANDROID_BOOT_TIMEOUT {
        let serial = android_devices(true)
            .into_iter()
            .find(|device| device.name == name)
            .map(|device| device.id);
        if let Some(serial) = serial
            && boot_completed(&serial)
        {
            return Ok(serial);
        }
        std::thread::sleep(Duration::from_secs(2));
    }
    Err(anyhow!(
        "the emulator {name} did not finish booting within {} seconds",
        ANDROID_BOOT_TIMEOUT.as_secs()
    ))
}

/// Whether the Android device has finished booting, so an app can be
/// installed.
fn boot_completed(serial: &str) -> bool {
    Command::new("adb")
        .args(["-s", serial, "shell", "getprop", "sys.boot_completed"])
        .output()
        .is_ok_and(|output| String::from_utf8_lossy(&output.stdout).trim() == "1")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Picks from a list of answers and remembers the prompts and options.
    struct Fake {
        /// The indexes to answer with, in order.
        answers: Vec<usize>,
        /// Every prompt shown, with its options.
        shown: Vec<(String, Vec<String>)>,
    }

    impl Fake {
        /// A fake that answers with `answers` in order.
        fn new(answers: &[usize]) -> Self {
            Self {
                answers: answers.to_vec(),
                shown: Vec::new(),
            }
        }
    }

    impl Pick for Fake {
        fn pick(&mut self, prompt: &str, options: &[String]) -> Result<usize> {
            self.shown.push((prompt.to_owned(), options.to_vec()));
            Ok(self.answers.remove(0))
        }
    }

    /// A running Android emulator.
    fn pixel() -> Device {
        Device {
            platform: Platform::Android,
            name: "Pixel_7".into(),
            id: "emulator-5554".into(),
            runtime: None,
            running: true,
        }
    }

    /// An iOS simulator of the given runtime.
    fn iphone(name: &str, runtime: &str, running: bool) -> Device {
        Device {
            platform: Platform::Ios,
            name: name.into(),
            id: format!("UDID-{name}-{runtime}"),
            runtime: Some(runtime.into()),
            running,
        }
    }

    /// An Android emulator that is not running.
    fn avd(name: &str) -> Device {
        Device {
            platform: Platform::Android,
            name: name.into(),
            id: name.into(),
            runtime: None,
            running: false,
        }
    }

    /// A `bootable` that fails the test when it is called.
    fn not_needed() -> Vec<Device> {
        panic!("the bootable devices should not be listed")
    }

    #[test]
    fn the_only_running_device_is_used_without_asking() {
        let mut fake = Fake::new(&[]);
        let device = choose("", None, vec![pixel()], not_needed, true, &mut fake).unwrap();
        assert_eq!(device, pixel());
        assert!(fake.shown.is_empty());

        let sim = iphone("iPhone 17", "iOS 27.2", true);
        let device = choose("", None, vec![sim.clone()], not_needed, false, &mut fake).unwrap();
        assert_eq!(device, sim);
    }

    #[test]
    fn several_running_devices_are_offered_in_a_terminal() {
        let sim = iphone("iPhone 17", "iOS 27.2", true);
        let mut fake = Fake::new(&[1]);
        let device = choose(
            "",
            None,
            vec![pixel(), sim.clone()],
            not_needed,
            true,
            &mut fake,
        )
        .unwrap();
        assert_eq!(device, sim);
        let (prompt, options) = &fake.shown[0];
        assert_eq!(prompt, "Run on:");
        assert!(options[0].starts_with("Pixel_7") && options[0].contains("emulator-5554"));
        assert!(options[1].contains("iOS 27.2") && options[1].ends_with("running"));
    }

    #[test]
    fn several_running_devices_are_an_error_outside_a_terminal() {
        let sim = iphone("iPhone 17", "iOS 27.2", true);
        let error = choose(
            "",
            None,
            vec![pixel(), sim],
            not_needed,
            false,
            &mut Fake::new(&[]),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("several devices are running"), "{error}");
        assert!(error.contains("Pixel_7, iPhone 17"), "{error}");
    }

    #[test]
    fn the_platform_limits_the_candidates() {
        let sim = iphone("iPhone 17", "iOS 27.2", true);
        let mut fake = Fake::new(&[]);
        let device = choose(
            "",
            Some(Platform::Ios),
            vec![pixel(), sim.clone()],
            not_needed,
            false,
            &mut fake,
        )
        .unwrap();
        assert_eq!(device, sim);
    }

    #[test]
    fn a_named_device_is_found_by_name_serial_or_udid() {
        let sim = iphone("iPhone 17", "iOS 27.2", true);
        let running = || vec![pixel(), sim.clone()];
        let mut fake = Fake::new(&[]);
        for wanted in ["Pixel_7", "emulator-5554"] {
            let device = choose(wanted, None, running(), not_needed, false, &mut fake).unwrap();
            assert_eq!(device, pixel());
        }
        let device = choose(&sim.id, None, running(), not_needed, false, &mut fake).unwrap();
        assert_eq!(device, sim);

        // a device that is not running is booted
        let device = choose(
            "Tablet",
            None,
            running(),
            || vec![avd("Tablet")],
            false,
            &mut fake,
        )
        .unwrap();
        assert_eq!(device, avd("Tablet"));

        let error = choose("Nope", None, running(), Vec::new, false, &mut fake)
            .unwrap_err()
            .to_string();
        assert!(error.contains("no device named \"Nope\""), "{error}");
    }

    #[test]
    fn with_nothing_running_the_short_list_is_offered() {
        let bootable = || {
            vec![
                avd("Pixel_7"),
                iphone("iPhone 16", "iOS 26.5", false),
                iphone("iPhone 17", "iOS 27.2", false),
                iphone("iPhone 17 Pro", "iOS 27.2", false),
            ]
        };
        let mut fake = Fake::new(&[1]);
        let device = choose("", None, Vec::new(), bootable, true, &mut fake).unwrap();
        assert_eq!(device, iphone("iPhone 17", "iOS 27.2", false));
        assert!(!device.running);

        let (prompt, options) = &fake.shown[0];
        assert_eq!(prompt, "Nothing is running. Boot:");
        assert_eq!(options.len(), 4);
        assert!(options[0].starts_with("Pixel_7"));
        assert!(options.iter().all(|option| !option.contains("26.5")));
        assert_eq!(options[3], MORE_SIMULATORS);
    }

    #[test]
    fn more_simulators_shows_every_runtime() {
        let bootable = || {
            vec![
                iphone("iPhone 16", "iOS 26.5", false),
                iphone("iPhone 17", "iOS 27.2", false),
            ]
        };
        let mut fake = Fake::new(&[1, 0]);
        let device = choose("", None, Vec::new(), bootable, true, &mut fake).unwrap();
        assert_eq!(device, iphone("iPhone 16", "iOS 26.5", false));
        assert_eq!(fake.shown[1].1.len(), 2);
    }

    #[test]
    fn with_nothing_running_outside_a_terminal_launch_is_suggested() {
        let error = choose(
            "",
            None,
            Vec::new(),
            || vec![avd("Pixel_7")],
            false,
            &mut Fake::new(&[]),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("krabik launch <name>"), "{error}");
        assert!(error.contains("Pixel_7"), "{error}");

        let error = choose("", None, Vec::new(), Vec::new, true, &mut Fake::new(&[]))
            .unwrap_err()
            .to_string();
        assert!(error.contains("none can be booted"), "{error}");
    }

    #[test]
    fn the_newest_runtime_is_found_by_version_number() {
        let devices = [
            iphone("A", "iOS 27.2", false),
            iphone("B", "iOS 27.10", false),
            iphone("C", "iOS 9.0", false),
            avd("Pixel_7"),
        ];
        let newest = newest_runtime_only(&devices);
        assert_eq!(newest, [iphone("B", "iOS 27.10", false)]);
        assert!(newest_runtime_only(&[avd("Pixel_7")]).is_empty());
    }
}
