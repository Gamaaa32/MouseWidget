//! mice.json schema. See CLAUDE.md -> "Config schema" for the human-readable version.
//!
//! Number rules:
//!   - vid / pid / usage_page / report_id / match values: number (decimal) or "0x.." string (hex)
//!   - `bytes` strings are ALWAYS hex, space/comma separated: "08 04 00 00"
//!   - offsets are plain decimal numbers, counted on the report DATA, i.e. WITHOUT the
//!     report-id byte (same as what the WebHID sniffer prints).

use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

pub const DEFAULT_CONFIG: &str = include_str!("../mice.default.json");

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    #[serde(default = "d_interval")]
    pub poll_interval_secs: u64,
    #[serde(default = "d_low")]
    pub low_battery_threshold: u8,
    /// Extra UI scale on top of Windows scaling (e.g. 1.1 on a 1440p @100% screen).
    #[serde(default = "d_scale")]
    pub ui_scale: f64,
    pub mice: Vec<MouseConfig>,
}
fn d_interval() -> u64 { 20 }
fn d_low() -> u8 { 20 }
fn d_scale() -> f64 { 1.0 }

#[derive(Debug, Clone, Deserialize)]
pub struct MouseConfig {
    pub id: String,
    pub name: String,
    /// logitech | gwolves | wlmouse | atk | crdrako | anything (used for the badge colour)
    pub brand: String,
    #[serde(default = "d_true")]
    pub enabled: bool,
    /// Opened when you click the mouse in the widget: a web driver URL (https://...) or a program
    /// path (e.g. Logitech G HUB).
    #[serde(default)]
    pub settings: Option<String>,
    pub driver: DriverConfig,
}
fn d_true() -> bool { true }

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DriverConfig {
    /// Logitech HID++ 2.0 (Lightspeed / Bolt receiver or wired).
    Logitech(LogitechConfig),
    /// Byte-level request/response, filled in from a WebHID sniff log.
    Generic(GenericConfig),
    /// Placeholder until the protocol is sniffed.
    Unconfigured,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LogitechConfig {
    /// Receiver PID. Leave out to use the first Logitech receiver that answers.
    #[serde(default, deserialize_with = "opt_hex_u16")]
    pub pid: Option<u16>,
    /// HID++ device index. Receiver-paired mice are usually 1; wired = 0xff. Leave out to auto-scan.
    #[serde(default, deserialize_with = "opt_hex_u8")]
    pub device_index: Option<u8>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GenericConfig {
    #[serde(deserialize_with = "hex_u16")]
    pub vid: u16,
    /// One PID or a list, e.g. ["0x5617", "0x5608"] = dongle + the mouse itself on its USB cable.
    #[serde(deserialize_with = "hex_u16_list")]
    pub pid: Vec<u16>,
    /// Strongly recommended: vendor collection, e.g. "0xff00" / "0xff02"
    #[serde(default, deserialize_with = "opt_hex_u16")]
    pub usage_page: Option<u16>,
    #[serde(default, deserialize_with = "opt_hex_u16")]
    pub usage: Option<u16>,
    #[serde(default)]
    pub interface: Option<i32>,
    /// To tell apart two dongles with identical vid/pid.
    #[serde(default)]
    pub serial: Option<String>,
    /// For identical dongles (same vid/pid/serial): ask each one something first and only use
    /// the dongle whose reply matches. Replies are read the same way as `response`.
    #[serde(default)]
    pub identify: Option<Identify>,
    /// Requests sent (in order) before `request`, e.g. a handshake. Replies are ignored.
    #[serde(default)]
    pub pre: Vec<Request>,
    pub request: Request,
    pub response: Response,
    #[serde(default = "d_timeout")]
    pub timeout_ms: u64,
}
fn d_timeout() -> u64 { 400 }

#[derive(Debug, Clone, Deserialize)]
pub struct Identify {
    pub request: Request,
    /// Recognises the reply to `request` (e.g. the command byte).
    #[serde(default)]
    pub matches: Vec<ByteMatch>,
    /// The reply must also match ALL of these, otherwise this dongle belongs to another mouse.
    pub expect: Vec<ByteMatch>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReportKind {
    Output,
    Feature,
    Input,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Request {
    /// "output" (sendReport) or "feature" (sendFeatureReport)
    pub kind: ReportKind,
    #[serde(deserialize_with = "hex_u8")]
    pub report_id: u8,
    /// Report data WITHOUT the report id.
    #[serde(deserialize_with = "hex_bytes")]
    pub bytes: Vec<u8>,
    /// Zero-pad data to this many bytes (the report size WebHID showed).
    #[serde(default)]
    pub pad_to: Option<usize>,
    /// Wait after sending (ms).
    #[serde(default)]
    pub delay_ms: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Response {
    /// "input" (inputreport event) or "feature" (receiveFeatureReport)
    pub kind: ReportKind,
    #[serde(deserialize_with = "hex_u8")]
    pub report_id: u8,
    /// All must match for a report to count as the battery reply.
    #[serde(default)]
    pub matches: Vec<ByteMatch>,
    pub battery: BatteryField,
    #[serde(default)]
    pub charging: Option<ByteMatch>,
    /// If ALL of these match, the dongle answered "mouse not connected".
    #[serde(default)]
    pub offline: Vec<ByteMatch>,
    /// Feature report buffer size (data bytes). Default 64.
    #[serde(default)]
    pub length: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ByteMatch {
    pub offset: usize,
    #[serde(deserialize_with = "hex_u8")]
    pub value: u8,
    #[serde(default = "d_mask", deserialize_with = "hex_u8")]
    pub mask: u8,
}
fn d_mask() -> u8 { 0xff }

#[derive(Debug, Clone, Deserialize)]
pub struct BatteryField {
    pub offset: usize,
    #[serde(default = "d_mask", deserialize_with = "hex_u8")]
    pub mask: u8,
    /// Raw value that means 100%. 100 for percent; e.g. 4 for 0..4 levels.
    #[serde(default = "d_max")]
    pub max: u16,
}
fn d_max() -> u16 { 100 }

impl ByteMatch {
    pub fn test(&self, data: &[u8]) -> Option<bool> {
        data.get(self.offset).map(|b| b & self.mask == self.value & self.mask)
    }
}

// ---------- number parsing helpers ----------

#[derive(Deserialize)]
#[serde(untagged)]
enum NumOrStr {
    N(u64),
    S(String),
}

fn parse_num(s: &str) -> Result<u64, String> {
    let t = s.trim();
    let r = match t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        Some(h) => u64::from_str_radix(h, 16),
        None => t.parse(),
    };
    r.map_err(|e| format!("bad number '{s}': {e}"))
}

fn ns(v: NumOrStr) -> Result<u64, String> {
    match v {
        NumOrStr::N(n) => Ok(n),
        NumOrStr::S(s) => parse_num(&s),
    }
}

fn hex_u16<'de, D: Deserializer<'de>>(d: D) -> Result<u16, D::Error> {
    let n = ns(NumOrStr::deserialize(d)?).map_err(D::Error::custom)?;
    u16::try_from(n).map_err(D::Error::custom)
}
fn hex_u8<'de, D: Deserializer<'de>>(d: D) -> Result<u8, D::Error> {
    let n = ns(NumOrStr::deserialize(d)?).map_err(D::Error::custom)?;
    u8::try_from(n).map_err(D::Error::custom)
}
fn hex_u16_list<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u16>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OneOrMany {
        One(NumOrStr),
        Many(Vec<NumOrStr>),
    }
    let v = match OneOrMany::deserialize(d)? {
        OneOrMany::One(x) => vec![x],
        OneOrMany::Many(v) => v,
    };
    v.into_iter()
        .map(|x| {
            let n = ns(x).map_err(D::Error::custom)?;
            u16::try_from(n).map_err(D::Error::custom)
        })
        .collect()
}
fn opt_hex_u16<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u16>, D::Error> {
    match Option::<NumOrStr>::deserialize(d)? {
        None => Ok(None),
        Some(v) => {
            let n = ns(v).map_err(D::Error::custom)?;
            u16::try_from(n).map(Some).map_err(D::Error::custom)
        }
    }
}
fn opt_hex_u8<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u8>, D::Error> {
    match Option::<NumOrStr>::deserialize(d)? {
        None => Ok(None),
        Some(v) => {
            let n = ns(v).map_err(D::Error::custom)?;
            u8::try_from(n).map(Some).map_err(D::Error::custom)
        }
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum BytesIn {
    S(String),
    A(Vec<NumOrStr>),
}

fn hex_bytes<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
    match BytesIn::deserialize(d)? {
        BytesIn::S(s) => s
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|t| !t.is_empty())
            .map(|t| {
                let t = t.trim_start_matches("0x").trim_start_matches("0X");
                u8::from_str_radix(t, 16).map_err(|e| D::Error::custom(format!("bad hex byte '{t}': {e}")))
            })
            .collect(),
        BytesIn::A(v) => v
            .into_iter()
            .map(|x| {
                let n = ns(x).map_err(D::Error::custom)?;
                u8::try_from(n).map_err(D::Error::custom)
            })
            .collect(),
    }
}

pub fn parse(json: &str) -> Result<Config, String> {
    // Some Windows editors save UTF-8 with a BOM, which serde_json rejects.
    serde_json::from_str(json.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())
}

/// A vendor/product claim made by mice.json; auto-detect leaves these alone.
/// An empty `pids` list claims the whole vendor (Logitech entry without `pid`).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Claim {
    pub vid: u16,
    pub pids: Vec<u16>,
}

pub fn claims(cfg: &Config) -> Vec<Claim> {
    cfg.mice
        .iter()
        .filter_map(|m| match &m.driver {
            DriverConfig::Logitech(c) => Some(Claim { vid: 0x046d, pids: c.pid.into_iter().collect() }),
            DriverConfig::Generic(c) => Some(Claim { vid: c.vid, pids: c.pid.clone() }),
            DriverConfig::Unconfigured => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn default_config_claims_owned_mice() {
        let c = super::claims(&super::parse(super::DEFAULT_CONFIG).unwrap());
        assert!(c.iter().any(|x| x.vid == 0x046d && x.pids.contains(&0xc0a9)));
        assert!(c.iter().any(|x| x.vid == 0x33e4 && x.pids.contains(&0x5617) && x.pids.contains(&0x5608)));
    }
}
