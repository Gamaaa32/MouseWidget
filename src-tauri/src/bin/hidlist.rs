//! Dev helper.
//!   cargo run --bin hidlist                      -> list every HID collection (find vid/pid/usage_page)
//!   cargo run --bin hidlist -- probe mice.json   -> poll each configured mouse once and print the result
//!   cargo run --bin hidlist -- probe mice.json --loop   -> same, every 3 s

use hidapi::HidApi;
use mouse_glass::{config, hid, Cache};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut api = HidApi::new().expect("hidapi init failed");

    // cargo run --bin hidlist -- send <vid> <pid> <usage_page> <usage> "<hex bytes, report id first>"
    // Writes one output report to that collection and prints every input report for 600 ms.
    if args.get(1).map(String::as_str) == Some("send") {
        let hex = |s: &str| u16::from_str_radix(s.trim_start_matches("0x"), 16).expect("bad hex number");
        let (vid, pid, up, u) = (hex(&args[2]), hex(&args[3]), hex(&args[4]), hex(&args[5]));
        let bytes: Vec<u8> = args[6]
            .split_whitespace()
            .map(|b| u8::from_str_radix(b, 16).expect("bad hex byte"))
            .collect();
        // optional 8th arg: which match to use when several identical dongles are plugged in (0-based)
        let nth: usize = args.get(7).map_or(0, |s| s.parse().expect("bad index"));
        let info = api
            .device_list()
            .filter(|d| d.vendor_id() == vid && d.product_id() == pid && d.usage_page() == up && d.usage() == u)
            .nth(nth)
            .expect("collection not found");
        let dev = info.open_device(&api).expect("cannot open collection");
        match dev.write(&bytes) {
            Ok(n) => println!("OUT ({n} bytes) {}", args[6]),
            Err(e) => println!("write failed: {e}"),
        }
        let end = std::time::Instant::now() + std::time::Duration::from_millis(600);
        while std::time::Instant::now() < end {
            let mut r = [0u8; 128];
            match dev.read_timeout(&mut r, 50) {
                Ok(n) if n > 0 => {
                    let s: Vec<String> = r[..n].iter().map(|b| format!("{b:02x}")).collect();
                    println!("IN  {}", s.join(" "));
                }
                Ok(_) => {}
                Err(e) => {
                    println!("read failed: {e}");
                    break;
                }
            }
        }
        return;
    }

    if args.get(1).map(String::as_str) == Some("probe") {
        let path = args.get(2).map(String::as_str).unwrap_or("mice.default.json");
        let looping = args.iter().any(|a| a == "--loop");
        let text = std::fs::read_to_string(path).expect("cannot read config");
        let cfg = config::parse(&text).expect("invalid config");
        let mut cache = Cache::new();
        loop {
            let _ = api.refresh_devices();
            for m in cfg.mice.iter().filter(|m| m.enabled) {
                let t = std::time::Instant::now();
                let r = hid::read(&api, &m.driver);
                println!("{:<28} {:<10} {:>4}ms  {:?}", m.name, m.brand, t.elapsed().as_millis(), r);
                let _ = mouse_glass::status_of(m, r, &mut cache);
            }
            if !looping {
                break;
            }
            println!("---");
            std::thread::sleep(std::time::Duration::from_secs(3));
        }
        return;
    }

    let mut list: Vec<_> = api.device_list().collect();
    list.sort_by_key(|d| (d.vendor_id(), d.product_id(), d.interface_number(), d.usage_page()));
    println!(
        "{:<6} {:<6} {:<4} {:<8} {:<6} {:<28} {:<24} {}",
        "VID", "PID", "IF", "USAGEPG", "USAGE", "PRODUCT", "MANUFACTURER", "SERIAL"
    );
    for d in list {
        println!(
            "{:04x}   {:04x}   {:<4} 0x{:04x}   0x{:04x} {:<28} {:<24} {}",
            d.vendor_id(),
            d.product_id(),
            d.interface_number(),
            d.usage_page(),
            d.usage(),
            d.product_string().unwrap_or("-"),
            d.manufacturer_string().unwrap_or("-"),
            d.serial_number().unwrap_or("-"),
        );
    }
    println!("\nVendor collections (usage page >= 0xff00) are where battery commands usually go.");
}
