//! Minimal HID report-descriptor parser, producing the same shape WebHID's
//! `HIDDevice.collections` has (only the parts the OpenMouse drivers read).

use serde::Serialize;

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Collection {
    pub usage_page: u16,
    pub usage: u16,
    pub input_reports: Vec<ReportInfo>,
    pub output_reports: Vec<ReportInfo>,
    pub feature_reports: Vec<ReportInfo>,
    pub children: Vec<Collection>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportInfo {
    pub report_id: u8,
    pub items: Vec<ReportItem>,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportItem {
    pub report_size: u32,
    pub report_count: u32,
}

#[derive(Clone, Copy, Default)]
struct Global {
    usage_page: u16,
    report_id: u8,
    report_size: u32,
    report_count: u32,
}

fn add(list: &mut Vec<ReportInfo>, id: u8, item: ReportItem) {
    match list.iter_mut().find(|r| r.report_id == id) {
        Some(r) => r.items.push(item),
        None => list.push(ReportInfo { report_id: id, items: vec![item] }),
    }
}

/// Data length in bytes of report `id` (without the report id), if the list declares it.
pub fn report_len(reports: &[ReportInfo], id: u8) -> Option<usize> {
    let r = reports.iter().find(|r| r.report_id == id)?;
    let bits: u32 = r.items.iter().map(|i| i.report_size * i.report_count).sum();
    Some(bits.div_ceil(8) as usize)
}

/// Returns the top-level collections. Malformed or truncated input ends parsing early.
pub fn parse(desc: &[u8]) -> Vec<Collection> {
    let mut top = Vec::new();
    let mut open: Vec<Collection> = Vec::new();
    let mut g = Global::default();
    let mut saved: Vec<Global> = Vec::new();
    let mut usage: Option<u32> = None;
    let mut i = 0;
    while i < desc.len() {
        let prefix = desc[i];
        if prefix == 0xfe {
            // long item: [0xfe, size, tag, data...]
            i += 3 + *desc.get(i + 1).unwrap_or(&0) as usize;
            continue;
        }
        let len = match prefix & 0x03 { 3 => 4, n => n as usize };
        let Some(data) = desc.get(i + 1..i + 1 + len) else { break };
        let value = data.iter().rev().fold(0u32, |v, &b| (v << 8) | b as u32);
        i += 1 + len;
        match prefix & 0xfc {
            0x04 => g.usage_page = value as u16,
            0x74 => g.report_size = value,
            0x84 => g.report_id = value as u8,
            0x94 => g.report_count = value,
            0xa4 => saved.push(g),
            0xb4 => g = saved.pop().unwrap_or(g),
            0x08 => usage = usage.or(Some(value)),
            0xa0 => {
                let u = usage.take().unwrap_or(0);
                let page = if len == 4 || u > 0xffff { (u >> 16) as u16 } else { g.usage_page };
                open.push(Collection { usage_page: page, usage: u as u16, ..Default::default() });
            }
            0xc0 => {
                if let Some(done) = open.pop() {
                    match open.last_mut() {
                        Some(parent) => parent.children.push(done),
                        None => top.push(done),
                    }
                }
                usage = None;
            }
            tag @ (0x80 | 0x90 | 0xb0) => {
                let item = ReportItem { report_size: g.report_size, report_count: g.report_count };
                // like WebHID, a report is listed on its collection and on every ancestor
                for c in &mut open {
                    let list = match tag {
                        0x80 => &mut c.input_reports,
                        0x90 => &mut c.output_reports,
                        _ => &mut c.feature_reports,
                    };
                    add(list, g.report_id, item);
                }
                usage = None;
            }
            _ => {}
        }
    }
    // unterminated collections still count
    while let Some(done) = open.pop() {
        match open.last_mut() {
            Some(parent) => parent.children.push(done),
            None => top.push(done),
        }
    }
    top
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn unnumbered_feature_report() {
        let c = parse(&[0x06, 0xff, 0xff, 0x09, 0x00, 0xa1, 0x01, 0x75, 0x08, 0x95, 0x40, 0xb1, 0x02, 0xc0]);
        assert_eq!((c[0].usage_page, c[0].usage), (0xffff, 0));
        let r = &c[0].feature_reports[0];
        assert_eq!((r.report_id, r.items[0].report_size, r.items[0].report_count), (0, 8, 64));
    }

    #[test]
    fn numbered_input_and_output() {
        let c = parse(&[0x06, 0x02, 0xff, 0x09, 0x02, 0xa1, 0x01, 0x85, 0x08, 0x75, 0x08, 0x95, 0x10,
                        0x09, 0x02, 0x81, 0x02, 0x09, 0x02, 0x91, 0x02, 0xc0]);
        assert_eq!(c[0].input_reports[0].report_id, 8);
        assert_eq!(c[0].output_reports[0].items[0].report_count, 16);
    }

    #[test]
    fn nested_collection_reports_also_belong_to_parent() {
        let c = parse(&[0x05, 0x01, 0x09, 0x02, 0xa1, 0x01, 0x09, 0x01, 0xa1, 0x00,
                        0x75, 0x08, 0x95, 0x01, 0x81, 0x02, 0xc0, 0xc0]);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].children.len(), 1);
        assert_eq!(c[0].input_reports.len(), 1);
        assert_eq!(c[0].children[0].input_reports.len(), 1);
    }

    #[test]
    fn report_length_in_bytes() {
        let c = parse(&[0x06, 0xff, 0xff, 0x09, 0x00, 0xa1, 0x01, 0x75, 0x08, 0x95, 0x40, 0xb1, 0x02, 0xc0]);
        assert_eq!(super::report_len(&c[0].feature_reports, 0), Some(64));
        assert_eq!(super::report_len(&c[0].feature_reports, 5), None);
    }

    #[test]
    fn truncated_descriptor_does_not_panic() {
        parse(&[0x06, 0xff]);
        parse(&[0xa1, 0x01]);
        parse(&[0xc0, 0xfe]);
    }
}
