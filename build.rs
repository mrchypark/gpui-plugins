fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    // ── iOS native Objective-C helpers & frameworks ──────────────────────────
    if target_os == "ios" {
        if std::env::var_os("CARGO_FEATURE_PERMISSION_HANDLER").is_some() {
            println!("cargo:rustc-link-lib=framework=Speech");
            println!("cargo:rustc-link-lib=framework=AppTrackingTransparency");
        }
    }

    println!("cargo:rerun-if-changed=src/location/GpuiLocation.m");
    if target_os == "ios" && std::env::var_os("CARGO_FEATURE_LOCATION").is_some() {
        cc::Build::new()
            .file("src/location/GpuiLocation.m")
            .flag("-fobjc-arc")
            .compile("gpui_plugins_location");
        println!("cargo:rustc-link-lib=framework=CoreLocation");
        println!("cargo:rustc-link-lib=framework=Foundation");
        println!("cargo:rustc-link-lib=framework=UIKit");
    }

    println!("cargo:rerun-if-changed=src/sensors/GpuiSensors.m");
    if target_os == "ios" && std::env::var_os("CARGO_FEATURE_SENSORS").is_some() {
        cc::Build::new()
            .file("src/sensors/GpuiSensors.m")
            .flag("-fobjc-arc")
            .compile("gpui_plugins_sensors");
        println!("cargo:rustc-link-lib=framework=CoreMotion");
        println!("cargo:rustc-link-lib=framework=Foundation");
        println!("cargo:rustc-link-lib=framework=UIKit");
    }

    println!("cargo:rerun-if-changed=src/media_session/GpuiMediaSession.m");
    if target_os == "ios" && std::env::var_os("CARGO_FEATURE_MEDIA_SESSION").is_some() {
        cc::Build::new()
            .file("src/media_session/GpuiMediaSession.m")
            .flag("-fobjc-arc")
            .compile("gpui_plugins_media_session");
        println!("cargo:rustc-link-lib=framework=MediaPlayer");
        println!("cargo:rustc-link-lib=framework=AVFoundation");
        println!("cargo:rustc-link-lib=framework=Foundation");
    }

    // ── macOS frameworks ─────────────────────────────────────────────────────
    if target_os == "macos" {
        println!("cargo:rustc-link-lib=framework=Foundation");
        if std::env::var_os("CARGO_FEATURE_LOCAL_AUTH").is_some() {
            println!("cargo:rustc-link-lib=framework=LocalAuthentication");
        }
        if std::env::var_os("CARGO_FEATURE_CONTACTS").is_some()
            || std::env::var_os("CARGO_FEATURE_PERMISSION_HANDLER").is_some()
        {
            println!("cargo:rustc-link-lib=framework=Contacts");
        }
        if std::env::var_os("CARGO_FEATURE_CALENDAR").is_some()
            || std::env::var_os("CARGO_FEATURE_PERMISSION_HANDLER").is_some()
        {
            println!("cargo:rustc-link-lib=framework=EventKit");
            println!("cargo:rustc-link-lib=framework=CoreGraphics");
        }
        if std::env::var_os("CARGO_FEATURE_PERMISSION_HANDLER").is_some() {
            println!("cargo:rustc-link-lib=framework=AVFoundation");
        }
        if std::env::var_os("CARGO_FEATURE_PERMISSION_HANDLER").is_some()
            || std::env::var_os("CARGO_FEATURE_LOCATION").is_some()
        {
            println!("cargo:rustc-link-lib=framework=CoreLocation");
        }
        if std::env::var_os("CARGO_FEATURE_CONNECTIVITY").is_some() {
            println!("cargo:rustc-link-lib=framework=Network");
        }
        if std::env::var_os("CARGO_FEATURE_BATTERY").is_some() {
            println!("cargo:rustc-link-lib=framework=IOKit");
            println!("cargo:rustc-link-lib=framework=CoreFoundation");
        }
    }
}
