//! Joins "what the file uses" with "what the CPU has".

use crate::cpu::Feature;
use crate::scan::Usage;

pub const LIMITS: [&str; 4] = [
    "A missing feature is a warning, not a proof of a crash: libraries such as OpenBLAS can choose code at run time.",
    "Shared libraries (.so, .dll) that the program loads are not checked.",
    "Linear disassembly can misread data inside code sections.",
    "TZCNT (counted as BMI1) also runs on old CPUs, as the older instruction BSF, so a missing BMI1 may be harmless.",
];

pub struct Row {
    pub name: &'static str,
    pub count: u64,
    pub first_address: u64,
    pub present: bool,
}

pub struct CheckResult {
    pub file: String,
    pub cpu: String,
    pub rows: Vec<Row>,
}

impl CheckResult {
    pub fn missing(&self) -> Vec<&'static str> {
        self.rows
            .iter()
            .filter(|row| !row.present)
            .map(|row| row.name)
            .collect()
    }

    pub fn summary(&self) -> String {
        let missing = self.missing();
        if missing.is_empty() {
            "All needed features are present.".to_string()
        } else {
            format!("Missing on this CPU: {}", missing.join(", "))
        }
    }
}

/// `saved_flags` is None when we ask the CPU of this machine.
pub fn make_rows(
    features: &[Feature],
    usage: &[Option<Usage>],
    saved_flags: Option<&[String]>,
) -> Vec<Row> {
    let mut rows = Vec::new();
    for (feature, used) in features.iter().zip(usage) {
        let Some(used) = used else {
            continue;
        };
        let present = match saved_flags {
            Some(flags) => flags.iter().any(|flag| flag == feature.linux_flag),
            None => (feature.detect)(),
        };
        rows.push(Row {
            name: feature.name,
            count: used.count,
            first_address: used.first_address,
            present,
        });
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpu::known_features;

    #[test]
    fn reports_missing_features() {
        let features = known_features();
        // Pretend the file uses every feature whose name starts with "AVX".
        let usage: Vec<Option<Usage>> = features
            .iter()
            .map(|f| {
                f.name.starts_with("AVX").then_some(Usage {
                    count: 1,
                    first_address: 0,
                })
            })
            .collect();
        let flags = vec!["avx".to_string(), "avx2".to_string()];

        let result = CheckResult {
            file: "test".to_string(),
            cpu: "test".to_string(),
            rows: make_rows(&features, &usage, Some(&flags)),
        };

        assert!(!result.missing().contains(&"AVX"));
        assert!(!result.missing().contains(&"AVX2"));
        assert!(result.missing().contains(&"AVX512F"));
    }

    #[test]
    fn uses_the_linux_name_of_a_flag() {
        let features = known_features();
        let usage: Vec<Option<Usage>> = features
            .iter()
            .map(|f| {
                (f.name == "SSE3").then_some(Usage {
                    count: 1,
                    first_address: 0,
                })
            })
            .collect();
        let flags = vec!["pni".to_string()];

        let rows = make_rows(&features, &usage, Some(&flags));
        assert!(rows[0].present);
    }
}
