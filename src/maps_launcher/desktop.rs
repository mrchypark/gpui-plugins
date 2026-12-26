use std::process::Command;

pub fn open_coordinates(
    latitude: f64,
    longitude: f64,
    label: Option<&str>,
) -> Result<bool, String> {
    let url = if cfg!(target_os = "macos") {
        match label.filter(|l| !l.trim().is_empty()) {
            Some(l) => format!(
                "https://maps.apple.com/?ll={latitude},{longitude}&q={}",
                encode_query(l)
            ),
            None => format!("https://maps.apple.com/?ll={latitude},{longitude}"),
        }
    } else {
        match label.filter(|l| !l.trim().is_empty()) {
            Some(l) => format!(
                "https://www.google.com/maps/search/?api=1&query={},{}%20{}",
                latitude,
                longitude,
                encode_query(l)
            ),
            None => format!("https://www.google.com/maps/search/?api=1&query={latitude},{longitude}"),
        }
    };
    open_url(&url)
}

pub fn open_query(query: &str) -> Result<bool, String> {
    let encoded = encode_query(query);
    let url = if cfg!(target_os = "macos") {
        format!("https://maps.apple.com/?q={encoded}")
    } else {
        format!("https://www.google.com/maps/search/?api=1&query={encoded}")
    };
    open_url(&url)
}

pub fn open_directions(
    dest_latitude: f64,
    dest_longitude: f64,
    _dest_label: Option<&str>,
) -> Result<bool, String> {
    let url = if cfg!(target_os = "macos") {
        format!("https://maps.apple.com/?daddr={dest_latitude},{dest_longitude}")
    } else {
        format!(
            "https://www.google.com/maps/dir/?api=1&destination={dest_latitude},{dest_longitude}"
        )
    };
    open_url(&url)
}

pub fn is_available() -> Result<bool, String> {
    Ok(true)
}

fn open_url(url: &str) -> Result<bool, String> {
    #[cfg(target_os = "macos")]
    let status = Command::new("open").arg(url).status();
    #[cfg(target_os = "windows")]
    let status = Command::new("cmd").args(["/C", "start", "", url]).status();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let status = Command::new("xdg-open").arg(url).status();
    Ok(status.map_err(|e| e.to_string())?.success())
}

fn encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}
