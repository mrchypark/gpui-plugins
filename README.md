# gpui-plugins

Cross-platform, feature-gated OS, hardware, and device plugins for GPUI applications across **iOS, Android, macOS, Windows, and Linux**.

Zero dependency on `gpui`, `gpui-fast`, or `gpui-mobile` — works with any GPUI host runtime.

## Architecture Boundary

| Layer | Owner | Capabilities |
| --- | --- | --- |
| **Core OS Shell** *(already in GPUI)* | `gpui` / `gpui-fast` / `gpui-mobile` | `clipboard`, `secure_storage` (`credentials`), `file_selector` (`prompt_for_paths`), `notifications`, `url_launcher` (`open_url`), `deeplink` (`on_open_urls`), windowing, menus, displays, screen capture, power/idle sleep |
| **Mobile Runtime & Views** | `gpui-mobile` | iOS/Android event loop, `platform_view_element`, view-coupled modules (`ar`, `camera`, `image_picker`, `maps`, `video_player`, `webview`) |
| **Device / Hardware / OS Plugins** | **`gpui-plugins`** | 22 feature-gated plugins below |

## Implemented Plugins (22)

| Feature | iOS | Android | macOS | Windows / Linux |
| --- | :---: | :---: | :---: | :---: |
| `path_provider` | Foundation | JNI (`getFilesDir`/`getCacheDir`) | `directories` + backup xattr | `directories` |
| `shared_preferences` | `NSUserDefaults` | `SharedPreferences` | JSON atomic store | JSON atomic store |
| `package_info` | `NSBundle` | `PackageManager` | `NSBundle` (fallback: exe) | exe metadata |
| `device_info` | `UIDevice` + `uname` | `Build` + `Settings` | `NSProcessInfo` + `uname` | OS/arch/host |
| `local_auth` | `LAContext` | `BiometricPrompt` | `LAContext` (Touch ID) | `ErrorNotAvailable` |
| `contacts` | `CNContactStore` | `ContactsContract` | `CNContactStore` | empty list |
| `calendar` | `EKEventStore` | `CalendarContract` | `EKEventStore` | unsupported error |
| `permission_handler` | Apple frameworks | `ActivityCompat` | `AVFoundation`/`Contacts`/`EventKit`/`CoreLocation` | unsupported error |
| `microphone` | `AVAudioRecorder`/`Engine` | `MediaRecorder`/`AudioRecord` | `cpal` + `hound` (WAV) | `cpal` + `hound` (WAV) |
| `audio` | `AVQueuePlayer` | `MediaPlayer` | `rodio` | `rodio` |
| `maps_launcher` | Apple Maps URL | Geo intent | `open` (Apple Maps) | `cmd`/`xdg-open` (Google Maps) |
| `network_info` | `NWPathMonitor`/ifaddrs | `WifiManager` | UDP local IPv4 | UDP local IPv4 |
| `ble` *(opt-in)* | `btleplug` (CoreBluetooth) | `btleplug` (vendored fixes) | `btleplug` (CoreBluetooth) | `btleplug` (WinRT/BlueZ) |
| `location` | `CoreLocation` | GMS/LocationManager | `CLLocationManager` service status + geometry helpers | geometry helpers |
| `sensors` | `CoreMotion` | `SensorManager` | unsupported error | unsupported error |
| `media_session` | `MPNowPlayingInfoCenter` | `MediaSession` | unsupported error | unsupported error |
| `battery` | `UIDevice` | `BatteryManager` | `IOKit` + `NSProcessInfo` low-power | `-1` / `Unknown` |
| `connectivity` | `NWPathMonitor` | `ConnectivityManager` | `NWPathMonitor` (`Network.framework`) | `None` |
| `share` | `UIActivityViewController` | `Intent.ACTION_SEND` | unsupported error | unsupported error |
| `vibration` | `UIImpactFeedbackGenerator` | `Vibrator` | unsupported error | unsupported error |
| `background` | `BGTaskScheduler` | `WorkManager` | unsupported error | unsupported error |
| `in_app_review` | `SKStoreReviewController` | Play In-App Review | unsupported error | unsupported error |

## Android Host Integration

Host runtimes (such as `gpui-mobile`) register JNI callbacks during initialization:

```rust
gpui_plugins::android_host::register_host(java_vm, activity_as_ptr);
```

When not explicitly registered, `android_host` falls back to `ndk_context::android_context()`.

## Verification

- `cargo test` (macOS): 46 passed, 0 failed
- `cargo check --features ble` (macOS)
- `cargo check --target aarch64-apple-ios-sim` (iOS Simulator, default and `--features ble`)
- `cargo check --target aarch64-linux-android` (Android)

## Related Repositories & Issues

- [`mrchypark/gpui-plugins#1`](https://github.com/mrchypark/gpui-plugins/issues/1) — Architecture & unification roadmap
- [`mrchypark/gpui-fast#1`](https://github.com/mrchypark/gpui-fast/issues/1) — Desktop core platform items
- [`mrchypark/gpui-mobile#14`](https://github.com/mrchypark/gpui-mobile/issues/14) — Extraction & desktop parity discussion

## License

Dual/triple-licensed under `GPL-3.0-or-later OR AGPL-3.0-or-later OR Apache-2.0` (matching `gpui-mobile`).
