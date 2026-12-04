//! Which HID paths belong together, and which devices the bridge must never touch.

/// Devices that must never be opened or written to by the WebHID bridge.
pub fn is_blocked(vid: u16, pid: u16) -> bool {
    // WLmouse over its cable (Beast G / Beast Max): the vendor interface errors on every
    // command and the cursor froze until a power cycle (sniffs/gwolves-wlmouse.md).
    matches!((vid, pid), (0x36a7, 0xa861) | (0x36a7, 0xa881))
}

/// Windows exposes every collection of an interface as its own path:
/// `\?\HID#VID_x&PID_y&MI_01&Col05#c&154719a2&0&0004#{guid}`.
/// WebHID shows one device per interface, so drop `&ColNN` and the trailing collection number
/// of the instance id; two identical dongles keep different instance ids.
pub fn group_key(path: &str) -> String {
    let lower = path.to_ascii_lowercase();
    let mut parts = lower.split('#').skip(1);
    let (Some(hardware), Some(instance)) = (parts.next(), parts.next()) else { return lower };
    let hardware = hardware.split("&col").next().unwrap_or(hardware);
    let instance = instance.rsplit_once('&').map_or(instance, |(head, _)| head);
    format!("{hardware}#{instance}")
}

#[cfg(test)]
mod tests {
    use super::{group_key, is_blocked};

    #[test]
    fn collections_of_one_interface_share_a_key() {
        let a = group_key(r"\?\HID#VID_373B&PID_1278&MI_01&Col01#c&154719a2&0&0000#{g}");
        let b = group_key(r"\?\HID#VID_373B&PID_1278&MI_01&Col05#c&154719a2&0&0004#{g}");
        let other = group_key(r"\?\HID#VID_373B&PID_1278&MI_01&Col01#c&99999999&0&0000#{g}");
        assert_eq!(a, b);
        assert_ne!(a, other); // second identical dongle
    }

    #[test]
    fn wired_wlmouse_is_blocked() {
        assert!(is_blocked(0x36a7, 0xa861));
        assert!(is_blocked(0x36a7, 0xa881));
        assert!(!is_blocked(0x36a7, 0xa860)); // Beast G dongle
        assert!(!is_blocked(0x36a7, 0xa880)); // Beast Max dongle
        assert!(!is_blocked(0x373b, 0x1278));
    }
}
