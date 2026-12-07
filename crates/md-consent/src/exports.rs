//! Owner unit: md-consent
//! Self-export (JSON, CSV, summary; no approval) and household export (PRV-017, PRV-018).

use md_types::ids::HouseholdId;
use md_types::time::Timestamp;

/// One exportable record, flattened to text fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportRecord {
    pub household: HouseholdId,
    pub kind: String,
    pub at: Timestamp,
    pub fields: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Export {
    pub json: String,
    pub csv: String,
    pub summary: String,
}

fn json_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn csv_cell(s: &str) -> String {
    // Leading =,+,-,@ would run as a formula in a spreadsheet; prefix a quote.
    let guarded = if s.starts_with(['=', '+', '-', '@']) { format!("'{s}") } else { s.to_owned() };
    format!("\"{}\"", guarded.replace('"', "\"\""))
}

fn render(records: &[&ExportRecord]) -> Export {
    let objs: Vec<String> = records
        .iter()
        .map(|r| {
            let mut o = format!("{{\"household\":\"{:032x}\",\"kind\":{},\"at\":{}", r.household.as_u128(), json_str(&r.kind), r.at.unix_millis());
            for (k, v) in &r.fields {
                o.push_str(&format!(",{}:{}", json_str(k), json_str(v)));
            }
            o.push('}');
            o
        })
        .collect();
    let mut csv = String::from("household,kind,at,fields\n");
    for r in records {
        let fields: Vec<String> = r.fields.iter().map(|(k, v)| format!("{k}={v}")).collect();
        csv.push_str(&format!("{:032x},{},{},{}\n", r.household.as_u128(), csv_cell(&r.kind), r.at.unix_millis(), csv_cell(&fields.join("; "))));
    }
    Export { json: format!("[{}]", objs.join(",")), csv, summary: format!("{} records", records.len()) }
}

/// The driver's own export: no approval parameter, nothing an employer must do.
pub fn driver_export(own_records: &[ExportRecord]) -> Export {
    render(&own_records.iter().collect::<Vec<_>>())
}

/// The employer's export: this household's records only.
pub fn household_export(household: HouseholdId, records: &[ExportRecord]) -> Export {
    render(&records.iter().filter(|r| r.household == household).collect::<Vec<_>>())
}
