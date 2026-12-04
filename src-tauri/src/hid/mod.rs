pub mod descriptor;
pub mod generic;
pub mod group;
pub mod logitech;

use crate::config::DriverConfig;
use hidapi::HidApi;

#[derive(Debug, Clone, PartialEq)]
pub enum Reading {
    /// Fresh value from the mouse.
    Ok { battery: u8, charging: bool },
    /// Dongle is plugged in, but the mouse did not answer (off / asleep / out of range).
    Asleep,
    /// Dongle not plugged in.
    Absent,
    /// No protocol configured yet.
    Unconfigured,
    Error(String),
}

pub fn read(api: &HidApi, driver: &DriverConfig) -> Reading {
    match driver {
        DriverConfig::Logitech(c) => logitech::read(api, c),
        DriverConfig::Generic(c) => generic::read(api, c),
        DriverConfig::Unconfigured => Reading::Unconfigured,
    }
}

/// Throw away input reports that queued up before our request.
pub(crate) fn drain(dev: &hidapi::HidDevice) {
    let mut junk = [0u8; 128];
    for _ in 0..64 {
        match dev.read_timeout(&mut junk, 0) {
            Ok(n) if n > 0 => continue,
            _ => break,
        }
    }
}
