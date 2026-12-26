use std::net::UdpSocket;

use super::NetworkInfo;

pub fn get_network_info() -> Result<NetworkInfo, String> {
    let wifi_ip = UdpSocket::bind("0.0.0.0:0")
        .and_then(|sock| {
            sock.connect("8.8.8.8:80")?;
            sock.local_addr()
        })
        .ok()
        .map(|addr| addr.ip().to_string());
    Ok(NetworkInfo {
        wifi_name: None,
        wifi_bssid: None,
        wifi_ip,
    })
}
