//! The list of CPU features we know, and how to ask a CPU about them.

use iced_x86::CpuidFeature;
use std::arch::is_x86_feature_detected;

pub struct Feature {
    /// The name the disassembler uses.
    pub id: CpuidFeature,
    pub name: &'static str,
    /// The name in /proc/cpuinfo. It is not always the same as `name`.
    pub linux_flag: &'static str,
    /// Asks the CPU of this machine.
    pub detect: fn() -> bool,
}

fn feature(
    id: CpuidFeature,
    name: &'static str,
    linux_flag: &'static str,
    detect: fn() -> bool,
) -> Feature {
    Feature {
        id,
        name,
        linux_flag,
        detect,
    }
}

/// Features that are not in this list are ignored.
#[rustfmt::skip]
pub fn known_features() -> Vec<Feature> {
    use CpuidFeature as F;
    vec![
        feature(F::SSE, "SSE", "sse", || is_x86_feature_detected!("sse")),
        feature(F::SSE2, "SSE2", "sse2", || is_x86_feature_detected!("sse2")),
        feature(F::SSE3, "SSE3", "pni", || is_x86_feature_detected!("sse3")),
        feature(F::SSSE3, "SSSE3", "ssse3", || is_x86_feature_detected!("ssse3")),
        feature(F::SSE4_1, "SSE4.1", "sse4_1", || is_x86_feature_detected!("sse4.1")),
        feature(F::SSE4_2, "SSE4.2", "sse4_2", || is_x86_feature_detected!("sse4.2")),
        feature(F::POPCNT, "POPCNT", "popcnt", || is_x86_feature_detected!("popcnt")),
        feature(F::LZCNT, "LZCNT", "abm", || is_x86_feature_detected!("lzcnt")),
        feature(F::MOVBE, "MOVBE", "movbe", || is_x86_feature_detected!("movbe")),
        feature(F::AES, "AES", "aes", || is_x86_feature_detected!("aes")),
        feature(F::PCLMULQDQ, "PCLMULQDQ", "pclmulqdq", || is_x86_feature_detected!("pclmulqdq")),
        feature(F::SHA, "SHA", "sha_ni", || is_x86_feature_detected!("sha")),
        feature(F::RDRAND, "RDRAND", "rdrand", || is_x86_feature_detected!("rdrand")),
        feature(F::RDSEED, "RDSEED", "rdseed", || is_x86_feature_detected!("rdseed")),
        feature(F::ADX, "ADX", "adx", || is_x86_feature_detected!("adx")),
        feature(F::BMI1, "BMI1", "bmi1", || is_x86_feature_detected!("bmi1")),
        feature(F::BMI2, "BMI2", "bmi2", || is_x86_feature_detected!("bmi2")),
        feature(F::AVX, "AVX", "avx", || is_x86_feature_detected!("avx")),
        feature(F::F16C, "F16C", "f16c", || is_x86_feature_detected!("f16c")),
        feature(F::FMA, "FMA", "fma", || is_x86_feature_detected!("fma")),
        feature(F::AVX2, "AVX2", "avx2", || is_x86_feature_detected!("avx2")),
        feature(F::GFNI, "GFNI", "gfni", || is_x86_feature_detected!("gfni")),
        feature(F::VAES, "VAES", "vaes", || is_x86_feature_detected!("vaes")),
        feature(F::VPCLMULQDQ, "VPCLMULQDQ", "vpclmulqdq", || is_x86_feature_detected!("vpclmulqdq")),
        feature(F::AVX512F, "AVX512F", "avx512f", || is_x86_feature_detected!("avx512f")),
        feature(F::AVX512CD, "AVX512CD", "avx512cd", || is_x86_feature_detected!("avx512cd")),
        feature(F::AVX512BW, "AVX512BW", "avx512bw", || is_x86_feature_detected!("avx512bw")),
        feature(F::AVX512DQ, "AVX512DQ", "avx512dq", || is_x86_feature_detected!("avx512dq")),
        feature(F::AVX512VL, "AVX512VL", "avx512vl", || is_x86_feature_detected!("avx512vl")),
        feature(F::AVX512_IFMA, "AVX512IFMA", "avx512ifma", || is_x86_feature_detected!("avx512ifma")),
        feature(F::AVX512_VBMI, "AVX512VBMI", "avx512vbmi", || is_x86_feature_detected!("avx512vbmi")),
        feature(F::AVX512_VBMI2, "AVX512VBMI2", "avx512_vbmi2", || is_x86_feature_detected!("avx512vbmi2")),
        feature(F::AVX512_VNNI, "AVX512VNNI", "avx512_vnni", || is_x86_feature_detected!("avx512vnni")),
        feature(F::AVX512_BITALG, "AVX512BITALG", "avx512_bitalg", || is_x86_feature_detected!("avx512bitalg")),
        feature(F::AVX512_VPOPCNTDQ, "AVX512VPOPCNTDQ", "avx512_vpopcntdq", || is_x86_feature_detected!("avx512vpopcntdq")),
        feature(F::AVX512_BF16, "AVX512BF16", "avx512_bf16", || is_x86_feature_detected!("avx512bf16")),
        feature(F::AVX512_FP16, "AVX512FP16", "avx512_fp16", || is_x86_feature_detected!("avx512fp16")),
    ]
}

/// Reads the flag list from the text of /proc/cpuinfo or lscpu.
/// Returns None when there is no "flags" line.
pub fn parse_flags(text: &str) -> Option<Vec<String>> {
    for line in text.lines() {
        if let Some((key, value)) = line.split_once(':') {
            // cpuinfo writes "flags", lscpu writes "Flags".
            if key.trim().eq_ignore_ascii_case("flags") {
                // cpuinfo repeats this line for every core; the first is enough.
                return Some(value.split_whitespace().map(String::from).collect());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_proc_cpuinfo() {
        let text = "processor\t: 0\nmodel name\t: Test CPU\nflags\t\t: fpu sse2 pni avx\n";
        assert_eq!(parse_flags(text).unwrap(), ["fpu", "sse2", "pni", "avx"]);
    }

    #[test]
    fn reads_lscpu() {
        let text = "Architecture: x86_64\nFlags:     sse2 avx2\n";
        assert_eq!(parse_flags(text).unwrap(), ["sse2", "avx2"]);
    }

    #[test]
    fn text_without_flags_gives_none() {
        assert!(parse_flags("hello\nvmx flags: ept\n").is_none());
    }
}
