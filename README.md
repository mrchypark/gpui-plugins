# gpui-plugins

Cross-platform, feature-gated OS, hardware, and device plugins for GPUI applications across **iOS, Android, macOS, Windows, and Linux**.

## Purpose

Keep the GPUI core window/renderer engine lean by separating optional OS/device/PIM integrations into dedicated feature-gated plugins:

- **`gpui-fast`** — Core windowing, renderer, layout, input/IME, and desktop OS shell (`gpui::Platform` for macOS, Windows, Linux).
- **`gpui-mobile`** — Mobile runtime and platform views (iOS, Android).
- **`gpui-plugins`** — Unified cross-platform APIs for device hardware, permissions, standard paths, audio/media, biometrics, and OS PIM services.

## Responsibility Boundary

| Layer | Owner | Capabilities |
| --- | --- | --- |
| **Core OS Shell** *(already in GPUI)* | `gpui` / `gpui-fast` | `credentials` (Keychain / Credential Manager), `prompt_for_paths` / `prompt_for_new_path` / `reveal_path` / `open_with_system`, `open_url` / `on_open_urls` / `register_url_scheme`, `show_system_notification` / `dismiss_system_notification`, `clipboard`, `screen_capture_sources`, `prevent_idle_sleep`, `displays`, `window_appearance`, `set_menus` |
| **Core Desktop Gaps** | `gpui-fast` | Window transparency/overlay surfaces, desktop accessibility (`NSAccessibility` / UIA / AT-SPI), parity fixes in existing `Platform` trait methods |
| **Mobile Runtime & Views** | `gpui-mobile` | iOS/Android event loop, native `platform_view_element`, mobile camera/AR overlay composition |
| **Device / Hardware / PIM Plugins** | **`gpui-plugins`** | `path_provider`, `microphone`, `audio`, `camera`, `local_auth`, `location`, `calendar`, `contacts`, `ble`, `sensors`, `share`, `permission_handler`, `webview`, `shared_preferences` |

> Desktop apps should use `gpui` / `gpui-fast` directly for capabilities already provided by `trait Platform` instead of duplicating them in plugins.

## Implementation Strategy

1. **Unify `gpui-mobile/src/packages/*` APIs** behind feature-gated modules/crates so apps avoid `#[cfg(target_os = ...)]` branching and per-app Objective-C/Win32 shims.
2. **Wrap mature Rust crates on desktop** where available:
   - `path_provider` → [`directories`](https://crates.io/crates/directories)
   - `microphone` / `audio` → [`cpal`](https://crates.io/crates/cpal) / [`rodio`](https://crates.io/crates/rodio)
   - `camera` → [`nokhwa`](https://crates.io/crates/nokhwa)
   - `ble` → [`btleplug`](https://crates.io/crates/btleplug)
3. **Use thin native OS bindings only where required** (`LocalAuthentication` / Windows Hello, `CoreLocation`, `EventKit`, `Contacts`). Unsupported capabilities on a target OS return explicit `Unsupported` errors.

## Planned Priority Tiers

- **P0 — Core Cross-Platform**: `path_provider`, `microphone`, `audio`, `local_auth`
- **P1 — Device & Capture**: `camera`, `permission_handler`, `share`, `ble`
- **P2 — OS PIM & Sensors**: `location`, `calendar`, `contacts`, `sensors`, `webview`

## Related Repositories & Issues

- [`mrchypark/gpui-fast#1`](https://github.com/mrchypark/gpui-fast/issues/1) — Desktop core platform items (accessibility, transparent surface, existing `Platform` parity)
- [`mrchypark/gpui-mobile#14`](https://github.com/mrchypark/gpui-mobile/issues/14) — Original mobile package / desktop parity discussion
- [`mrchypark/gpui-plugins#1`](https://github.com/mrchypark/gpui-plugins/issues/1) — Architecture & unification roadmap