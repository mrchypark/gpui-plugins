//! Cross-platform OS, hardware, and device plugins for GPUI.
//!
//! Each plugin is feature-gated and provides a single Rust API across
//! iOS, Android, macOS, Windows, and Linux. Core OS shell APIs already
//! provided by `gpui::Platform` (clipboard, credentials, file dialogs,
//! notifications, URL/deep links) intentionally remain in `gpui` / `gpui-fast`
//! and `gpui-mobile`.

#[cfg(any(target_os = "ios", target_os = "macos"))]
pub(crate) mod apple_util;

#[cfg(target_os = "android")]
pub mod android_host;

#[cfg(feature = "package_info")]
pub mod package_info;

#[cfg(feature = "device_info")]
pub mod device_info;

#[cfg(feature = "path_provider")]
pub mod path_provider;

#[cfg(feature = "shared_preferences")]
pub mod shared_preferences;

#[cfg(feature = "vibration")]
pub mod vibration;

#[cfg(feature = "connectivity")]
pub mod connectivity;

#[cfg(feature = "network_info")]
pub mod network_info;

#[cfg(feature = "battery")]
pub mod battery;

#[cfg(feature = "share")]
pub mod share;

#[cfg(feature = "sensors")]
pub mod sensors;

#[cfg(feature = "permission_handler")]
pub mod permission_handler;

#[cfg(feature = "location")]
pub mod location;

#[cfg(feature = "ble")]
pub mod ble;

#[cfg(feature = "audio")]
pub mod audio;

#[cfg(feature = "media_session")]
pub mod media_session;

#[cfg(feature = "in_app_review")]
pub mod in_app_review;

#[cfg(feature = "local_auth")]
pub mod local_auth;

#[cfg(feature = "contacts")]
pub mod contacts;

#[cfg(feature = "calendar")]
pub mod calendar;

#[cfg(feature = "maps_launcher")]
pub mod maps_launcher;

#[cfg(feature = "microphone")]
pub mod microphone;

#[cfg(feature = "background")]
pub mod background;

#[cfg(all(test, not(any(target_os = "ios", target_os = "android"))))]
mod desktop_tests {
    use super::*;

    #[test]
    fn path_provider_returns_valid_paths() {
        let tmp = path_provider::temporary_directory().unwrap();
        assert!(tmp.exists());
        let sup = path_provider::support_directory().unwrap();
        assert!(!sup.as_os_str().is_empty());
        let cache = path_provider::cache_directory().unwrap();
        assert!(!cache.as_os_str().is_empty());
        let docs = path_provider::documents_directory().unwrap();
        assert!(!docs.as_os_str().is_empty());
    }

    #[test]
    fn shared_preferences_roundtrips_typed_values() {
        let file = std::env::temp_dir()
            .join(format!("gpui_plugins_prefs_test_{}.json", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let prefs = shared_preferences::desktop::DesktopSharedPreferences::with_path(file.clone());
        assert!(!prefs.contains_key("name"));
        prefs.set_string("name", "conalog").unwrap();
        prefs.set_int("count", 42).unwrap();
        prefs.set_bool("enabled", true).unwrap();
        assert_eq!(prefs.get_string("name").as_deref(), Some("conalog"));
        assert_eq!(prefs.get_int("name"), None);
        assert_eq!(prefs.get_int("count"), Some(42));
        assert_eq!(prefs.get_bool("enabled"), Some(true));
        prefs.remove("name").unwrap();
        assert!(!prefs.contains_key("name"));
        prefs.clear().unwrap();
        assert_eq!(prefs.get_int("count"), None);
        let _ = std::fs::remove_file(&file);
    }

    #[test]
    fn device_and_package_info_populate() {
        let dev = device_info::get_device_info().unwrap();
        assert!(!dev.model.is_empty());
        assert!(!dev.manufacturer.is_empty());
        let pkg = package_info::get_package_info().unwrap();
        assert!(!pkg.package_name.is_empty());
    }

    #[test]
    fn location_distance_and_network_info_work() {
        let d = location::distance_between(37.5665, 126.9780, 37.5665, 126.9780);
        assert!(d < 0.01);
        let net = network_info::get_network_info().unwrap();
        let _ = net.wifi_ip;
    }

    #[test]
    fn local_auth_and_maps_launcher_query_cleanly() {
        assert!(local_auth::is_device_supported().is_ok());
        assert!(local_auth::can_authenticate().is_ok());
        assert!(local_auth::get_available_biometrics().is_ok());
        assert_eq!(maps_launcher::is_available().unwrap(), true);
    }

    #[test]
    fn connectivity_battery_location_and_permission_service_query_cleanly() {
        let _ = connectivity::check_connectivity();
        let info = battery::battery_info();
        assert!((-1..=100).contains(&info.level));
        assert!(location::is_location_service_enabled().is_ok());
        #[cfg(target_os = "macos")]
        {
            assert!(permission_handler::service_status(
                permission_handler::Permission::LocationWhenInUse
            )
            .is_ok());
        }
    }
}
