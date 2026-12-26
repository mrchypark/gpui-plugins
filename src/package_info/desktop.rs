use super::PackageInfo;

pub fn get_package_info() -> Result<PackageInfo, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let name = exe
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("app")
        .to_string();
    Ok(PackageInfo {
        app_name: name.clone(),
        package_name: name,
        version: "0.0.0".to_string(),
        build_number: "0".to_string(),
    })
}
