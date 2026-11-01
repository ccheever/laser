pub mod decode;
pub mod differential;
mod guard;
mod spec_dump;
mod stats;
pub mod timing;
use std::{fs, path::Path};

pub const MAX_BYTES: usize = 1 << 30;
unsafe extern "C" {
    fn lz4_block_decode2(src: *const u8, n: usize, dst: *mut u8, cap: usize) -> i32;
    fn lz4_block_decode(src: *const u8, n: usize, dst: *mut u8, cap: usize) -> i32;
    fn LZ4_decompress_safe(src: *const u8, dst: *mut u8, n: i32, cap: i32) -> i32;
    fn LZ4_decompress_fast(src: *const u8, dst: *mut u8, original: i32) -> i32;
    fn decomp_laser_o3(src: *const u8, n: usize, dst: *mut u8, cap: usize) -> i32;
    fn decomp_laser_o0(src: *const u8, n: usize, dst: *mut u8, cap: usize) -> i32;
    fn decomp_m0_LZ4_decompress_safe(src: *const u8, dst: *mut u8, n: i32, cap: i32) -> i32;
    fn decomp_m1_LZ4_decompress_safe(src: *const u8, dst: *mut u8, n: i32, cap: i32) -> i32;
    fn decomp_m2_LZ4_decompress_safe(src: *const u8, dst: *mut u8, n: i32, cap: i32) -> i32;
    fn decomp_m3_LZ4_decompress_safe(src: *const u8, dst: *mut u8, n: i32, cap: i32) -> i32;
    fn decomp_m4_LZ4_decompress_safe(src: *const u8, dst: *mut u8, n: i32, cap: i32) -> i32;
    fn decomp_m5_LZ4_decompress_safe(src: *const u8, dst: *mut u8, n: i32, cap: i32) -> i32;
    fn decomp_m6_LZ4_decompress_safe(src: *const u8, dst: *mut u8, n: i32, cap: i32) -> i32;
    fn decomp_m7_LZ4_decompress_safe(src: *const u8, dst: *mut u8, n: i32, cap: i32) -> i32;
    fn decomp_exact_LZ4_decompress_safe(src: *const u8, dst: *mut u8, n: i32, cap: i32) -> i32;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    Rust,
    Safe,
    Strict,
    Fast,
    O3,
    O0,
    Words,
    Words2,
    Parse,
    NoLit,
    NoSmall,
    NoLarge,
    RefMask(u8),
    RustMask(u8),
    Exact,
}
impl Arm {
    pub fn name(self) -> &'static str {
        match self {
            Self::Rust => "a-rust",
            Self::Safe => "b-safe",
            Self::Strict => "b-strict",
            Self::Fast => "b-fast",
            Self::O3 => "c-o3",
            Self::O0 => "c-o0",
            Self::Words => "d-words",
            Self::Words2 => "d-words2",
            Self::Parse => "a-parse",
            Self::NoLit => "a-no-lit",
            Self::NoSmall => "a-no-small",
            Self::NoLarge => "a-no-large",
            Self::Exact => "b-exact-copy",
            Self::RefMask(m) => [
                "b-mask0", "b-mask1", "b-mask2", "b-mask3", "b-mask4", "b-mask5", "b-mask6",
                "b-mask7",
            ][m as usize],
            Self::RustMask(m) => [
                "a-mask0", "a-mask1", "a-mask2", "a-mask3", "a-mask4", "a-mask5", "a-mask6",
                "a-mask7",
            ][m as usize],
        }
    }
    pub fn parse(s: &str) -> Result<Self, String> {
        if let Some(mask) = s
            .strip_prefix("b-mask")
            .and_then(|x| x.parse::<u8>().ok())
            .filter(|&m| m < 8)
        {
            return Ok(Self::RefMask(mask));
        }
        if let Some(mask) = s
            .strip_prefix("a-mask")
            .and_then(|x| x.parse::<u8>().ok())
            .filter(|&m| m < 8)
        {
            return Ok(Self::RustMask(mask));
        }
        [
            Self::Rust,
            Self::Safe,
            Self::Strict,
            Self::Fast,
            Self::O3,
            Self::O0,
            Self::Words,
            Self::Words2,
            Self::Parse,
            Self::NoLit,
            Self::NoSmall,
            Self::NoLarge,
            Self::Exact,
        ]
        .into_iter()
        .find(|a| a.name() == s)
        .ok_or_else(|| format!("unknown arm {s}"))
    }
    pub fn diagnostic(self) -> bool {
        matches!(
            self,
            Self::Parse
                | Self::NoLit
                | Self::NoSmall
                | Self::NoLarge
                | Self::RefMask(0..=6)
                | Self::RustMask(0..=6)
        )
    }
}

// [inferred] The unsafe boundary is supplied C, emitted C, and audited words. Fast is
// invoked only after a strict decoder has checked an immutable block and exact size.
pub fn run(arm: Arm, src: &[u8], dst: &mut [u8], original: usize) -> i32 {
    assert!(
        arm != Arm::Fast,
        "use run_validated for the unchecked reference"
    );
    // [inferred] All these entries are bounded even for malformed inputs.
    unsafe { run_validated(arm, src, dst, original) }
}

/// # Safety
/// For Arm::Fast, src must be a strictly valid independent LZ4 block decoding to
/// exactly original bytes; dst must contain at least original writable bytes.
/// Raw safe acceptance alone is insufficient. No other arm needs this precondition.
/// Fast has no malformed-input contract.
pub unsafe fn run_validated(arm: Arm, src: &[u8], dst: &mut [u8], original: usize) -> i32 {
    assert!(src.len() <= MAX_BYTES && dst.len() <= MAX_BYTES);
    let result = match arm {
        Arm::Rust => decode::decode::<15>(src, dst),
        Arm::Parse => decode::decode::<0>(src, dst),
        Arm::NoLit => decode::decode::<14>(src, dst),
        Arm::NoSmall => decode::decode::<13>(src, dst),
        Arm::NoLarge => decode::decode::<11>(src, dst),
        Arm::Exact => {
            return unsafe {
                decomp_exact_LZ4_decompress_safe(
                    src.as_ptr(),
                    dst.as_mut_ptr(),
                    src.len() as i32,
                    dst.len() as i32,
                )
            };
        }
        Arm::RustMask(mask) => match mask {
            0 => decode::decode::<0>(src, dst),
            1 => decode::decode::<1>(src, dst),
            2 => decode::decode::<2>(src, dst),
            3 => decode::decode::<3>(src, dst),
            4 => decode::decode::<4>(src, dst),
            5 => decode::decode::<5>(src, dst),
            6 => decode::decode::<6>(src, dst),
            7 => decode::decode::<7>(src, dst),
            _ => unreachable!(),
        },
        Arm::RefMask(mask) => {
            let function = match mask {
                0 => decomp_m0_LZ4_decompress_safe,
                1 => decomp_m1_LZ4_decompress_safe,
                2 => decomp_m2_LZ4_decompress_safe,
                3 => decomp_m3_LZ4_decompress_safe,
                4 => decomp_m4_LZ4_decompress_safe,
                5 => decomp_m5_LZ4_decompress_safe,
                6 => decomp_m6_LZ4_decompress_safe,
                7 => decomp_m7_LZ4_decompress_safe,
                _ => unreachable!(),
            };
            return unsafe {
                function(
                    src.as_ptr(),
                    dst.as_mut_ptr(),
                    src.len() as i32,
                    dst.len() as i32,
                )
            };
        }
        Arm::Strict => {
            if decode::decode::<0>(src, dst).is_err() {
                return -1;
            }
            return unsafe {
                LZ4_decompress_safe(
                    src.as_ptr(),
                    dst.as_mut_ptr(),
                    src.len() as i32,
                    dst.len() as i32,
                )
            };
        }
        Arm::Safe => {
            return unsafe {
                LZ4_decompress_safe(
                    src.as_ptr(),
                    dst.as_mut_ptr(),
                    src.len() as i32,
                    dst.len() as i32,
                )
            };
        }
        Arm::O3 => {
            return unsafe {
                decomp_laser_o3(src.as_ptr(), src.len(), dst.as_mut_ptr(), dst.len())
            };
        }
        Arm::Words => {
            return unsafe {
                lz4_block_decode(src.as_ptr(), src.len(), dst.as_mut_ptr(), dst.len())
            };
        }
        Arm::Words2 => {
            return unsafe {
                lz4_block_decode2(src.as_ptr(), src.len(), dst.as_mut_ptr(), dst.len())
            };
        }
        Arm::O0 => {
            return unsafe {
                decomp_laser_o0(src.as_ptr(), src.len(), dst.as_mut_ptr(), dst.len())
            };
        }
        Arm::Fast => {
            // [inferred] Never expose the unchecked API on an arbitrary input.
            let consumed =
                unsafe { LZ4_decompress_fast(src.as_ptr(), dst.as_mut_ptr(), original as i32) };
            return if consumed == src.len() as i32 {
                original as i32
            } else {
                -1
            };
        }
    };
    result.map_or(-1, |n| n as i32)
}

pub struct Block {
    pub src: Vec<u8>,
    pub decoded: usize,
}
pub struct Pack {
    pub blocks: Vec<Block>,
    pub bytes: usize,
    pub compressed: usize,
}
impl Pack {
    pub fn read(path: impl AsRef<Path>) -> Result<Self, String> {
        let data = fs::read(path).map_err(|e| e.to_string())?;
        if data.get(..4) != Some(b"L4S0") {
            return Err("bad pack magic".into());
        }
        let mut i = 4;
        let word = |i: &mut usize| -> Result<usize, String> {
            let raw = data.get(*i..*i + 4).ok_or("short pack")?;
            *i += 4;
            Ok(u32::from_le_bytes(raw.try_into().unwrap()) as usize)
        };
        let count = word(&mut i)?;
        if count == 0 || count > 1_000_000 {
            return Err("bad block count".into());
        }
        let (mut blocks, mut bytes, mut compressed) = (vec![], 0usize, 0usize);
        for _ in 0..count {
            let n = word(&mut i)?;
            let decoded = word(&mut i)?;
            if n > MAX_BYTES || decoded > MAX_BYTES {
                return Err("block exceeds limit".into());
            }
            let src = data.get(i..i + n).ok_or("short compressed block")?.to_vec();
            i += n;
            bytes = bytes.checked_add(decoded).ok_or("size overflow")?;
            compressed += n;
            blocks.push(Block { src, decoded });
        }
        if i != data.len() {
            return Err("trailing pack bytes".into());
        }
        Ok(Self {
            blocks,
            bytes,
            compressed,
        })
    }
}

pub fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c < ' ' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod reference_tests {
    use super::*;
    #[test]
    fn raw_reference_permissiveness_is_not_silent() {
        let mut dst = [0xa5; 74];
        let zero = [0x10, 0, 0, 0, 0x50, b'a', b'b', b'c', b'd', b'e'];
        let end = [0x10, 0, 1, 0, 0x50, b'a', b'b', b'c', b'd', b'e'];
        for src in [&zero[..], &end[..]] {
            assert_eq!(run(Arm::Safe, src, &mut dst, 0), 10);
            for arm in [
                Arm::Rust,
                Arm::Strict,
                Arm::O3,
                Arm::O0,
                Arm::Words,
                Arm::Words2,
            ] {
                assert_eq!(run(arm, src, &mut dst, 0), -1);
            }
        }
    }
    #[test]
    fn all_builds_copy_overlap_with_exact_capacity() {
        let src = [0x14, b'x', 1, 0, 0x50, b'a', b'b', b'c', b'd', b'e'];
        for arm in [
            Arm::Rust,
            Arm::Safe,
            Arm::Strict,
            Arm::O3,
            Arm::O0,
            Arm::RefMask(7),
            Arm::Exact,
            Arm::Words,
            Arm::Words2,
        ] {
            let mut dst = [0xa5; 14];
            assert_eq!(run(arm, &src, &mut dst, 14), 14);
            assert_eq!(&dst, b"xxxxxxxxxabcde");
            assert!(run(arm, &src, &mut dst[..13], 14) < 0);
        }
    }
    #[test]
    fn guard_pages_with_zero_padding_and_slack() {
        for at_end in [false, true] {
            let src = crate::guard::Guarded::new(b"\x50hello", at_end);
            for arm in [
                Arm::Rust,
                Arm::Safe,
                Arm::Strict,
                Arm::O3,
                Arm::O0,
                Arm::Words,
                Arm::Words2,
            ] {
                let mut dst = crate::guard::Guarded::new(&[0; 5], at_end);
                assert_eq!(run(arm, src.bytes(), dst.bytes_mut(), 5), 5);
                assert_eq!(dst.bytes(), b"hello");
            }
        }
    }
}
