pub fn is_location_service_enabled() -> Result<bool, String> {
    objc2::rc::autoreleasepool(|_| unsafe {
        let enabled: bool = msg_send![class!(CLLocationManager), locationServicesEnabled];
        Ok(enabled)
    })
}

use objc2::{class, msg_send};
