//! Text for the terminal and for --json.

use crate::result::{CheckResult, LIMITS};
use serde_json::{json, Value};

const GREEN: &str = "32";
const RED: &str = "31";
const BOLD: &str = "1";

fn paint(text: &str, code: &str, colour: bool) -> String {
    if colour {
        format!("\x1b[{code}m{text}\x1b[0m")
    } else {
        text.to_string()
    }
}

pub fn table(result: &CheckResult, colour: bool) -> String {
    let mut out = format!("File: {}\nCPU:  {}\n\n", result.file, result.cpu);

    let header = format!(
        "{:<16} {:>12}  {:<18} {}",
        "FEATURE", "INSTRUCTIONS", "FIRST ADDRESS", "PRESENT"
    );
    out += &paint(&header, BOLD, colour);
    out += "\n";

    for row in &result.rows {
        let present = if row.present {
            paint("yes", GREEN, colour)
        } else {
            paint("NO", RED, colour)
        };
        let address = format!("{:#x}", row.first_address);
        out += &format!(
            "{:<16} {:>12}  {:<18} {}\n",
            row.name, row.count, address, present
        );
    }

    let summary_colour = if result.missing().is_empty() {
        GREEN
    } else {
        RED
    };
    out += &format!("\n{}\n\n", paint(&result.summary(), summary_colour, colour));

    for limit in LIMITS {
        out += &format!("Note: {limit}\n");
    }
    out
}

pub fn json_text(result: &CheckResult) -> String {
    let features: Vec<Value> = result
        .rows
        .iter()
        .map(|row| {
            json!({
                "feature": row.name,
                "instructions": row.count,
                "first_address": format!("{:#x}", row.first_address),
                "present": row.present,
            })
        })
        .collect();

    let value = json!({
        "file": result.file,
        "cpu": result.cpu,
        "features": features,
        "missing": result.missing(),
        "limits": LIMITS,
    });
    format!("{value:#}\n")
}
