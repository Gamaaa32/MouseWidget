//! HID access for the JavaScript WebHID stand-in (ui/hidshim.js). One "device" = all Windows
//! collections of one interface. Blocked devices (hid/group.rs) are never listed or opened.

use hidapi::{HidApi, HidDevice};
use mouse_glass::hid::descriptor::{self, report_len, Collection};
use mouse_glass::hid::group::{group_key, is_blocked};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use std::ffi::CString;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, State};

struct Part {
    handle: HidDevice,
    collections: Vec<Collection>,
}

struct Open {
    parts: Vec<Part>,
    alive: Arc<AtomicBool>,
    /// widget detector and panel may hold the same device
    users: u32,
}

#[derive(Default)]
pub struct Bridge(Mutex<HashMap<String, Open>>);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    key: String,
    vendor_id: u16,
    product_id: u16,
    product_name: String,
    collections: Vec<Collection>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    key: String,
    report_id: u8,
    data: Vec<u8>,
}

struct Group {
    vendor_id: u16,
    product_id: u16,
    product_name: String,
    paths: Vec<CString>,
}

fn groups(api: &HidApi) -> BTreeMap<String, Group> {
    let mut out: BTreeMap<String, Group> = BTreeMap::new();
    for d in api.device_list() {
        if is_blocked(d.vendor_id(), d.product_id()) {
            continue;
        }
        let key = group_key(&d.path().to_string_lossy());
        out.entry(key)
            .or_insert_with(|| Group {
                vendor_id: d.vendor_id(),
                product_id: d.product_id(),
                product_name: d.product_string().unwrap_or_default().to_string(),
                paths: Vec::new(),
            })
            .paths
            .push(d.path().to_owned());
    }
    out
}

fn collections_of(handle: &HidDevice) -> Vec<Collection> {
    let mut buf = [0u8; 4096];
    match handle.get_report_descriptor(&mut buf) {
        Ok(n) => descriptor::parse(&buf[..n]),
        Err(_) => Vec::new(),
    }
}

fn api() -> Result<HidApi, String> {
    HidApi::new().map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn hid_list() -> Result<Vec<DeviceInfo>, String> {
    let api = api()?;
    Ok(groups(&api)
        .into_iter()
        .map(|(key, g)| DeviceInfo {
            key,
            vendor_id: g.vendor_id,
            product_id: g.product_id,
            product_name: g.product_name,
            // Windows refuses to open some collections (keyboard); those are simply left out.
            collections: g
                .paths
                .iter()
                .filter_map(|p| api.open_path(p).ok())
                .flat_map(|h| collections_of(&h))
                .collect(),
        })
        .collect())
}

#[tauri::command(async)]
pub fn hid_open(app: AppHandle, bridge: State<Bridge>, key: String) -> Result<(), String> {
    let mut open = bridge.0.lock().unwrap();
    if let Some(o) = open.get_mut(&key) {
        o.users += 1;
        return Ok(());
    }
    let api = api()?;
    let group = groups(&api).remove(&key).ok_or("device not found")?;
    let alive = Arc::new(AtomicBool::new(true));
    let mut parts = Vec::new();
    for path in &group.paths {
        let Ok(handle) = api.open_path(path) else { continue };
        let collections = collections_of(&handle);
        let ids: Vec<u8> = collections.iter().flat_map(|c| c.input_reports.iter().map(|r| r.report_id)).collect();
        if !ids.is_empty() {
            if let Ok(reader) = api.open_path(path) {
                spawn_reader(app.clone(), key.clone(), reader, ids.iter().any(|&i| i != 0), alive.clone());
            }
        }
        parts.push(Part { handle, collections });
    }
    if parts.is_empty() {
        return Err("cannot open device".into());
    }
    open.insert(key, Open { parts, alive, users: 1 });
    Ok(())
}

fn spawn_reader(app: AppHandle, key: String, dev: HidDevice, numbered: bool, alive: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let mut buf = [0u8; 1024];
        while alive.load(Ordering::Relaxed) {
            match dev.read_timeout(&mut buf, 100) {
                Ok(0) => {}
                Ok(n) => {
                    let (report_id, data) = if numbered { (buf[0], &buf[1..n]) } else { (0, &buf[..n]) };
                    let _ = app.emit("hid-input", Input { key: key.clone(), report_id, data: data.to_vec() });
                }
                Err(_) => break, // unplugged
            }
        }
    });
}

#[tauri::command(async)]
pub fn hid_close(bridge: State<Bridge>, key: String) {
    let mut open = bridge.0.lock().unwrap();
    let Some(o) = open.get_mut(&key) else { return };
    o.users -= 1;
    if o.users == 0 {
        o.alive.store(false, Ordering::Relaxed);
        open.remove(&key);
    }
}

impl Bridge {
    /// A destroyed panel cannot close its handles itself.
    pub fn close_all(&self) {
        for (_, o) in self.0.lock().unwrap().drain() {
            o.alive.store(false, Ordering::Relaxed);
        }
    }
}

/// Finds the collection that declares this report and returns it with the report's data length.
fn find<'a>(o: &'a Open, feature: bool, id: u8) -> Result<(&'a HidDevice, usize), String> {
    o.parts
        .iter()
        .find_map(|p| {
            p.collections.iter().find_map(|c| {
                let list = if feature { &c.feature_reports } else { &c.output_reports };
                report_len(list, id).map(|len| (&p.handle, len))
            })
        })
        .ok_or_else(|| format!("device has no such report (id {id})"))
}

#[tauri::command(async)]
pub fn hid_send(bridge: State<Bridge>, key: String, kind: String, report_id: u8, data: Vec<u8>) -> Result<(), String> {
    let open = bridge.0.lock().unwrap();
    let o = open.get(&key).ok_or("device is not open")?;
    let feature = kind == "feature";
    let (handle, len) = find(o, feature, report_id)?;
    let mut buf = vec![report_id];
    buf.extend_from_slice(&data);
    // Windows wants the full declared report length
    buf.resize(buf.len().max(len + 1), 0);
    let result = if feature { handle.send_feature_report(&buf) } else { handle.write(&buf).map(|_| ()) };
    result.map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn hid_get_feature(bridge: State<Bridge>, key: String, report_id: u8) -> Result<Vec<u8>, String> {
    let open = bridge.0.lock().unwrap();
    let o = open.get(&key).ok_or("device is not open")?;
    let (handle, len) = find(o, true, report_id)?;
    let mut buf = vec![0u8; len + 1];
    buf[0] = report_id;
    let n = handle.get_feature_report(&mut buf).map_err(|e| e.to_string())?;
    // Like Chrome: numbered reports keep their id byte, report id 0 is not included.
    let start = if report_id == 0 { 1 } else { 0 };
    Ok(buf.get(start..n).unwrap_or_default().to_vec())
}
