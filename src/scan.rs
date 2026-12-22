//! Reads an ELF or PE file and counts the CPU features of its instructions.

use crate::cpu::Feature;
use iced_x86::{Decoder, DecoderOptions, Instruction};
use object::{Architecture, BinaryFormat, Object, ObjectSection, SectionKind};

/// How often one feature is used in the file.
pub struct Usage {
    pub count: u64,
    pub first_address: u64,
}

/// Returns one entry per known feature, in the same order as `features`.
/// None means the file does not use that feature.
pub fn scan_file(data: &[u8], features: &[Feature]) -> Result<Vec<Option<Usage>>, String> {
    let file = object::File::parse(data).map_err(|e| format!("cannot read this binary: {e}"))?;

    if !matches!(file.format(), BinaryFormat::Elf | BinaryFormat::Pe) {
        return Err("only ELF and PE files are supported".to_string());
    }
    if file.architecture() != Architecture::X86_64 {
        return Err("only x86-64 files are supported".to_string());
    }

    let mut usage: Vec<Option<Usage>> = features.iter().map(|_| None).collect();
    let mut code_sections = 0;

    for section in file.sections() {
        if section.kind() != SectionKind::Text {
            continue;
        }
        let code = section
            .data()
            .map_err(|e| format!("cannot read a code section: {e}"))?;
        scan_code(code, section.address(), features, &mut usage);
        code_sections += 1;
    }

    if code_sections == 0 {
        return Err("no executable section found".to_string());
    }
    Ok(usage)
}

/// Disassembles the bytes one instruction after another (linear disassembly).
fn scan_code(code: &[u8], address: u64, features: &[Feature], usage: &mut [Option<Usage>]) {
    let mut decoder = Decoder::with_ip(64, code, address, DecoderOptions::NONE);
    let mut instruction = Instruction::default();

    while decoder.can_decode() {
        decoder.decode_out(&mut instruction);
        if instruction.is_invalid() {
            continue;
        }
        for id in instruction.cpuid_features() {
            if let Some(index) = features.iter().position(|f| f.id == *id) {
                add_use(&mut usage[index], instruction.ip());
            }
        }
    }
}

fn add_use(slot: &mut Option<Usage>, address: u64) {
    match slot {
        Some(usage) => {
            usage.count += 1;
            usage.first_address = usage.first_address.min(address);
        }
        None => {
            *slot = Some(Usage {
                count: 1,
                first_address: address,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cpu::known_features;
    use object::write;

    const VADDPS_YMM: [u8; 4] = [0xC5, 0xF4, 0x58, 0xC2]; // AVX
    const VPADDD_YMM: [u8; 4] = [0xC5, 0xF5, 0xFE, 0xC2]; // AVX2
    const ADDPD_XMM: [u8; 4] = [0x66, 0x0F, 0x58, 0xC1]; // SSE2
    const VADDPS_ZMM: [u8; 6] = [0x62, 0xF1, 0x74, 0x48, 0x58, 0xC2]; // AVX-512

    /// Scans raw bytes and returns (feature name, count, first address).
    fn scan_bytes(code: &[u8]) -> Vec<(&'static str, u64, u64)> {
        let features = known_features();
        let mut usage: Vec<Option<Usage>> = features.iter().map(|_| None).collect();
        scan_code(code, 0x1000, &features, &mut usage);
        names(&features, &usage)
    }

    fn names(features: &[Feature], usage: &[Option<Usage>]) -> Vec<(&'static str, u64, u64)> {
        features
            .iter()
            .zip(usage)
            .filter_map(|(f, u)| u.as_ref().map(|u| (f.name, u.count, u.first_address)))
            .collect()
    }

    #[test]
    fn counts_sse2_avx_and_avx2() {
        let code = [
            &ADDPD_XMM[..],
            &VADDPS_YMM[..],
            &VPADDD_YMM[..],
            &VADDPS_YMM[..],
        ]
        .concat();
        assert_eq!(
            scan_bytes(&code),
            [("SSE2", 1, 0x1000), ("AVX", 2, 0x1004), ("AVX2", 1, 0x1008)]
        );
    }

    #[test]
    fn finds_avx512() {
        assert_eq!(scan_bytes(&VADDPS_ZMM), [("AVX512F", 1, 0x1000)]);
    }

    fn make_file(architecture: Architecture, kind: SectionKind) -> Vec<u8> {
        let mut file =
            write::Object::new(BinaryFormat::Elf, architecture, object::Endianness::Little);
        let section = file.add_section(Vec::new(), b".code".to_vec(), kind);
        file.append_section_data(section, &VADDPS_YMM, 16);
        file.write().unwrap()
    }

    #[test]
    fn reads_an_elf_file() {
        let data = make_file(Architecture::X86_64, SectionKind::Text);
        let features = known_features();
        let usage = scan_file(&data, &features).unwrap();
        assert_eq!(names(&features, &usage), [("AVX", 1, 0)]);
    }

    #[test]
    fn rejects_bad_files() {
        let features = known_features();
        assert!(scan_file(b"this is not a program", &features).is_err());
        assert!(scan_file(b"", &features).is_err());

        let arm = make_file(Architecture::Aarch64, SectionKind::Text);
        assert!(scan_file(&arm, &features).is_err());

        let no_code = make_file(Architecture::X86_64, SectionKind::Data);
        assert!(scan_file(&no_code, &features).is_err());
    }
}
