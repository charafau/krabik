# Write a plugin

A plugin puts native code behind a typed Rust API: a platform call with no view, a native view,
or both. This recipe writes a small battery plugin with one call and one stream, then adds a
view, and uses it from an app. [Plugins](../design/plugins.md) explains how it all works.

## 1. Create the crate

```sh
krabik plugin new krabik-battery --package dev.example
```

This creates `krabik-battery/` with a sample API (`hello`), a Kotlin and a Swift implementation of
it, the generated files, and the test that keeps them current. `--view` adds a sample native
view as well. The crate builds as it is, so start from it.

## 2. Declare the API

Replace the module in `src/lib.rs`:

```rust,ignore
#[krabik_ui_dsl::plugin(channel = "dev.example.battery")]
pub mod api {
    /// Whether the device is charging.
    pub enum Charging { Charging, Discharging, Full, Unknown }

    /// One reading.
    pub struct Battery {
        /// From 0 to 100.
        pub level: i32,
        pub charging: Charging,
    }

    /// Calls into the platform's battery API.
    pub trait Batteries {
        /// The current reading.
        fn read() -> Battery;
        /// A reading whenever it changes.
        #[stream]
        fn changes() -> Battery;
    }
}

pub use api::*;
```

The rules are in [The API module](../design/plugins.md#the-api-module). Two to remember: only
the module's own structs and enums can cross, besides the basic types (`Vec<u8>` crosses as
`ByteArray` and `Data`), and `#[plugin]` derives `Clone`, `Debug` and `PartialEq` for them, so do
not derive those yourself.

Values cross as real Kotlin and Swift objects: Rust calls a generated bridge through JNI or the
Objective-C runtime, and builds a `Battery` itself. [How values
cross](../design/plugins.md#how-values-cross) has the whole mapping.

## 3. Generate the native sides

```sh
krabik plugin generate
```

This writes `android/src/main/java/dev/example/krabik_battery/KrabikBatteryGenerated.kt` and
`ios/Sources/KrabikBatteryGenerated.swift`. Run it again after every change to the module.
`cargo test` fails when you forget.

## 4. Implement it in Kotlin

The generated interface `Batteries` has one method per call, which receives a typed result. A
stream also receives a typed sink and returns what stops it:

```kotlin
package dev.example.krabik_battery

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.BatteryManager
import dev.krabik.ui.KrabikPlugin
import dev.krabik.ui.KrabikPluginBinding
import dev.krabik.ui.KrabikResult
import dev.krabik.ui.KrabikStream

class KrabikBatteryPlugin : KrabikPlugin, Batteries {
    private lateinit var context: Context

    override fun onAttach(binding: KrabikPluginBinding) {
        context = binding.context
        Batteries.setUp(binding, this)
    }

    override fun read(result: KrabikResult<Battery>) {
        val intent = context.registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
        if (intent == null) result.error("unavailable", "no battery") else result.success(reading(intent))
    }

    override fun changes(stream: KrabikStream<Battery>): () -> Unit {
        val receiver = object : BroadcastReceiver() {
            override fun onReceive(context: Context, intent: Intent) {
                stream.success(reading(intent))
            }
        }
        context.registerReceiver(receiver, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
        return { context.unregisterReceiver(receiver) }
    }

    private fun reading(intent: Intent) = Battery(
        level = intent.getIntExtra(BatteryManager.EXTRA_LEVEL, 0),
        charging = when (intent.getIntExtra(BatteryManager.EXTRA_STATUS, -1)) {
            BatteryManager.BATTERY_STATUS_CHARGING -> Charging.Charging
            BatteryManager.BATTERY_STATUS_FULL -> Charging.Full
            BatteryManager.BATTERY_STATUS_DISCHARGING -> Charging.Discharging
            else -> Charging.Unknown
        },
    )
}
```

The class name is the one `Cargo.toml` names (`android = { ..., plugin =
"KrabikBatteryPlugin" }`); the generated registrant creates it by that name. The binding gives the application context and the current activity,
and lets a plugin hear permission results, activity results and new intents. Calls and listens
run on the main thread. Answers and events may be sent from any thread.

## 5. Implement it in Swift

The Swift types are nested in an enum named after the crate, here `KrabikBattery`. Every plugin's
Swift is compiled into the app's one module, so give your own top-level types the plugin's prefix:

```swift
import UIKit

final class KrabikBatteryPlugin: NSObject, KrabikPlugin, KrabikBattery.Batteries {
    func onAttach(_ binding: KrabikPluginBinding) {
        UIDevice.current.isBatteryMonitoringEnabled = true
        KrabikBattery.setUp(binding, batteries: self)
    }

    func read(result: KrabikResult<KrabikBattery.Battery>) {
        result.success(Self.reading())
    }

    func changes(stream: KrabikStream<KrabikBattery.Battery>) -> () -> Void {
        let center = NotificationCenter.default
        let observers = [UIDevice.batteryLevelDidChangeNotification, UIDevice.batteryStateDidChangeNotification]
            .map { center.addObserver(forName: $0, object: nil, queue: .main) { _ in stream.success(Self.reading()) } }
        return { observers.forEach(center.removeObserver) }
    }

    private static func reading() -> KrabikBattery.Battery {
        let device = UIDevice.current
        let charging: KrabikBattery.Charging = switch device.batteryState {
        case .charging: .charging
        case .full: .full
        case .unplugged: .discharging
        default: .unknown
        }
        return KrabikBattery.Battery(level: Int32(max(device.batteryLevel, 0) * 100), charging: charging)
    }
}
```

The class needs `init()`, because the generated registrant creates it. A plugin that uses system
frameworks or Swift packages lists them in its metadata:

```toml
ios = { plugin = "KrabikBatteryPlugin", frameworks = ["CoreLocation"],
        packages = [{ name = "Lottie", url = "https://github.com/airbnb/lottie-spm", from = "4.5.0" }],
        info_plist = ["NSLocationWhenInUseUsageDescription"] }
```

`info_plist` lists the keys the app must set. `krabik plugin sync` warns when they are missing.
Android dependencies go in the plugin's own `android/build.gradle.kts`, and its manifest entries
in `android/src/main/AndroidManifest.xml`. Both are merged into the app.

## 6. Use it from an app

In the app's `rust/Cargo.toml`:

```toml
krabik-battery = { path = "../../krabik-battery" }
```

Then call it like any other work, and return the stream from `subscriptions`:

```rust,ignore
use krabik_battery::{Batteries, Battery};

enum Msg { Refresh, Read(Result<Battery, PluginError>) }

fn update(&mut self, msg: Msg) -> Command<Msg> {
    match msg {
        Msg::Refresh => return Batteries::read(Msg::Read),
        Msg::Read(Ok(battery)) => self.level = Some(battery.level),
        Msg::Read(Err(error)) => self.error = Some(error.to_string()),
    }
    Command::none()
}

fn subscriptions(&self) -> Vec<Subscription<Msg>> {
    vec![Batteries::changes("battery", Msg::Read)]
}
```

`krabik run` links the plugin before it builds. After changing the app's dependencies outside
`krabik run`, for example before opening Android Studio or Xcode, run `krabik plugin sync` in the
app's directory.

## 7. Add a view

A struct marked `#[view]` in the same module is a native view:

```rust,ignore
    /// A gauge that shows a level.
    #[view]
    pub struct Gauge {
        #[arg]
        pub level: i32,
        pub label: Option<String>,
        /// The user tapped the gauge.
        #[event]
        pub tapped: (),
    }
```

After `krabik plugin generate`, implement the generated interface and register it in `onAttach`:

```kotlin
GaugeView.register(binding) { context, events -> AndroidGauge(context, events) }

private class AndroidGauge(context: Context, events: GaugeView.Events) : GaugeView {
    override val view = ProgressBar(context, null, android.R.attr.progressBarStyleHorizontal).apply {
        setOnClickListener { events.tapped() }
    }
    override fun update(props: GaugeProps) {
        view.progress = props.level
    }
}
```

```swift
KrabikBattery.register(binding, gauge: { events in KrabikBatteryGauge(events) })

private final class KrabikBatteryGauge: KrabikBattery.GaugeView {
    let bar = UIProgressView()
    init(_ events: KrabikBattery.GaugeEvents) { /* add a tap that calls events.tapped() */ }
    var view: UIView { bar }
    func update(_ props: KrabikBattery.GaugeProps) { bar.progress = Float(props.level) / 100 }
}
```

The app places it like any widget:

```rust,ignore
Gauge::new(self.level).label(Some("Battery".into())).on_tapped(Msg::Refresh).height(24)
```

Give it a size, as with any native view: it is never measured. `update` runs on creation and
whenever the properties change, with all of them. Keep a view cheap to update, and skip work
when nothing it shows changed.

## What the compiler will not catch

- **Stale generated files.** The generated Kotlin and Swift are older than the module. The
  plugin's own `cargo test` catches this; the app's build does not. Calls then fail with
  `PluginError::Decode`, naming the bridge method that does not exist or the value that did not
  have the declared type.
- **An unlinked plugin.** The app gained the plugin outside `krabik run` and nobody ran `krabik
  plugin sync`. Calls fail with `PluginError::MissingPlugin`, and views stay empty with a
  "no native view is registered" line in the log. The same error comes back when the plugin is
  linked but its `onAttach` does not call `setUp`.
- **Answering twice, or never.** A second answer is logged and dropped. A call that is never
  answered leaves its `Command` waiting forever. Answer in every branch, including errors.
- **A Swift class name used by two plugins.** The app fails to compile with a redeclaration
  error. Prefix your own Swift types.
- **A missing declaration.** iOS ends an app that asks for a protected resource without the
  Info.plist key. A plugin like `krabik-permissions` checks the key first; do the same in yours.

## Checklist

1. `krabik plugin new`, then edit the API module.
2. `krabik plugin generate`; `cargo test` in the plugin passes.
3. Kotlin and Swift implement the generated interfaces and register in `onAttach`, and the
   plugin classes named in `Cargo.toml` exist.
4. Add the dependency to the app; `krabik run` on both platforms.
5. Test the app's `update` with the answers as plain values, for example
   `Msg::Read(Ok(Battery { .. }))`. Test the native side with Espresso and XCUITest, as the
   showcase does for `krabik-permissions` and `krabik-rating`.
