//! [inferred] Compact prototype tape, separate conversion pass, canonical projection.
//! @ref LLP 0002.003.002#3-decisions — J3 prototype only; no proof claim
use crate::{
    Arm, Workspace,
    conversion::{self, Converter},
};

#[repr(C)]
#[derive(Default)]
struct Counts {
    tape: usize,
    strings: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct R3Float {
    pub significand: u64,
    pub span: u64,
    pub exponent: i32,
    pub target_flags: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct R3LeafCall {
    pos: usize,
    limit: usize,
    offset: usize,
}
#[repr(C)]
struct R3TraceCounts {
    tape: usize,
    strings: usize,
    floats: usize,
    trace: *mut R3LeafCall,
    calls: usize,
}
#[repr(C)]
#[derive(Default)]
struct R3Counts {
    tape: usize,
    strings: usize,
    floats: usize,
}
unsafe extern "C" {
    fn json_stage2_r3_record(
        src: *const u8,
        n: usize,
        indexes: *const u32,
        count: usize,
        tape: *mut u64,
        bytes: *mut u8,
        stack: *mut u8,
        floats: *mut R3Float,
        counts: *mut R3TraceCounts,
    ) -> bool;
    fn json_r3_replay_leaf(
        src: *const u8,
        calls: *const R3LeafCall,
        count: usize,
        bytes: *mut u8,
        empty: bool,
    ) -> usize;
    fn json_stage2_r3(
        src: *const u8,
        n: usize,
        indexes: *const u32,
        count: usize,
        tape: *mut u64,
        bytes: *mut u8,
        stack: *mut u8,
        floats: *mut R3Float,
        counts: *mut R3Counts,
    ) -> bool;
    fn json_r3_convert(src: *const u8, floats: *const R3Float, count: usize, tape: *mut u64);

    fn json_simd_convert_tape(src: *const u8, spans: *const u64, tape: *mut u64, count: usize);
    fn json_stage2_o3(
        src: *const u8,
        n: usize,
        indexes: *mut u32,
        count: usize,
        tape: *mut u64,
        bytes: *mut u8,
        stack: *mut u8,
        counts: *mut Counts,
    ) -> bool;
    fn json_stage2_nocheck(
        src: *const u8,
        n: usize,
        indexes: *mut u32,
        count: usize,
        tape: *mut u64,
        bytes: *mut u8,
        stack: *mut u8,
        counts: *mut Counts,
    ) -> bool;
    fn json_stage2_hand(
        src: *const u8,
        n: usize,
        indexes: *mut u32,
        count: usize,
        tape: *mut u64,
        bytes: *mut u8,
        stack: *mut u8,
        counts: *mut Counts,
    ) -> bool;
}

pub(crate) struct Prototype {
    pub converter: Converter,
    pub r3: bool,
    pub floats: Vec<R3Float>,
    pub nfloats: usize,
    pub leaf_calls: Vec<R3LeafCall>,
    pub tape: Vec<u64>,
    pub ntape: usize,
    pub stack: Vec<u8>,
    // [inferred] Immutable span snapshot only for repeated conversion-only profiling.
    // It is prepared outside timing; complete parsing never reads or writes it.
    pub raw_spans: Vec<u64>,
}
impl Prototype {
    pub fn new(n: usize, arm: Arm) -> Self {
        Self {
            converter: Converter::default(),
            r3: arm == Arm::Stage2R3,
            floats: if arm == Arm::Stage2R3 {
                vec![R3Float::default(); n / 3 + 1]
            } else {
                vec![]
            },
            nfloats: 0,
            leaf_calls: vec![],
            tape: vec![0; n + 2],
            ntape: 0,
            stack: vec![0; 1024],
            raw_spans: vec![],
        }
    }
    pub fn serial(&mut self, src: &[u8], n: usize, w: &mut Workspace, arm: Arm) -> bool {
        if self.r3 {
            let mut counts = R3Counts::default();
            let valid = unsafe {
                json_stage2_r3(
                    src.as_ptr(),
                    n,
                    w.indexes.as_ptr(),
                    w.nindex,
                    self.tape.as_mut_ptr(),
                    w.strings.as_mut_ptr(),
                    self.stack.as_mut_ptr(),
                    self.floats.as_mut_ptr(),
                    &mut counts,
                )
            };
            self.ntape = counts.tape;
            self.nfloats = counts.floats;
            w.nstring = counts.strings;
            return valid;
        }
        let mut counts = Counts::default();
        let valid = unsafe {
            (match arm {
                Arm::Stage2O3 => json_stage2_o3,
                Arm::Stage2NoCheck => json_stage2_nocheck,
                Arm::Stage2Hand => json_stage2_hand,
                _ => unreachable!(),
            })(
                src.as_ptr(),
                n,
                w.indexes.as_mut_ptr(),
                w.nindex,
                self.tape.as_mut_ptr(),
                w.strings.as_mut_ptr(),
                self.stack.as_mut_ptr(),
                &mut counts,
            )
        };
        self.ntape = counts.tape;
        w.nstring = counts.strings;
        valid
    }
    pub fn convert(&mut self, src: &[u8], scratch: &mut [u8], snapshot: bool) {
        if self.r3 {
            // Descriptors are immutable: conversion-only repeats need no tape snapshot.
            unsafe {
                json_r3_convert(
                    src.as_ptr(),
                    self.floats.as_ptr(),
                    self.nfloats,
                    self.tape.as_mut_ptr(),
                )
            };
            return;
        }
        if self.converter == Converter::Simdjson {
            // The C++ host pass reads only spans from a successful grammar call.
            // Both input/output prefixes have ntape initialized words; spans are
            // within src and number payloads always follow their tag-6 headers.
            assert!(self.ntape <= self.tape.len());
            let spans = if snapshot {
                self.raw_spans[..self.ntape].as_ptr()
            } else {
                self.tape.as_ptr()
            };
            unsafe {
                json_simd_convert_tape(src.as_ptr(), spans, self.tape.as_mut_ptr(), self.ntape)
            };
            return;
        }
        let mut i = 0;
        while i < self.ntape {
            let head = if snapshot {
                self.raw_spans[i]
            } else {
                self.tape[i]
            };
            if head == 6 {
                let span = if snapshot {
                    self.raw_spans[i + 1]
                } else {
                    self.tape[i + 1]
                };
                let event = conversion::convert(
                    src,
                    (span & 0xffff_ffff) as usize,
                    (span >> 32) as usize,
                    scratch,
                    self.converter,
                );
                self.tape[i] = event.kind as u64;
                self.tape[i + 1] = event.a as u64;
                i += 2;
            } else {
                i += 1;
            }
        }
    }
    pub fn prepare_leaf_profile(&mut self, src: &[u8], n: usize, w: &mut Workspace) {
        assert!(self.r3);
        self.leaf_calls = vec![R3LeafCall::default(); n + 1];
        let mut counts = R3TraceCounts {
            tape: 0,
            strings: 0,
            floats: 0,
            trace: self.leaf_calls.as_mut_ptr(),
            calls: 0,
        };
        assert!(unsafe {
            json_stage2_r3_record(
                src.as_ptr(),
                n,
                w.indexes.as_ptr(),
                w.nindex,
                self.tape.as_mut_ptr(),
                w.strings.as_mut_ptr(),
                self.stack.as_mut_ptr(),
                self.floats.as_mut_ptr(),
                &mut counts,
            )
        });
        self.leaf_calls.truncate(counts.calls);
        self.ntape = counts.tape;
        self.nfloats = counts.floats;
        w.nstring = counts.strings;
    }
    pub fn replay_leaf(&self, src: &[u8], bytes: &mut [u8], empty: bool) {
        std::hint::black_box(unsafe {
            json_r3_replay_leaf(
                src.as_ptr(),
                self.leaf_calls.as_ptr(),
                self.leaf_calls.len(),
                bytes.as_mut_ptr(),
                empty,
            )
        });
    }
    pub fn projection(&self, strings: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < self.ntape {
            let word = self.tape[i];
            let tag = (word & 255) as u8;
            out.push(tag);
            if tag == 5 {
                let offset = ((word >> 8) & 0x0fff_ffff) as usize;
                let len = (word >> 36) as usize;
                out.extend((len as u64).to_le_bytes());
                out.extend(&strings[offset..offset + len]);
            } else if matches!(tag, 7..=9) {
                i += 1;
                out.extend(self.tape[i].to_le_bytes());
            } else {
                assert!(
                    matches!(tag, 1..=4 | 10..=12),
                    "unconverted compact word {word:x}"
                );
            }
            i += 1;
        }
        out
    }
    // [observed] Count branch/copy opportunities outside conversion-only timing.
    pub fn number_stats(&self, src: &[u8]) -> String {
        if self.r3 {
            let fs = &self.floats[..self.nfloats];
            let truncated = fs.iter().filter(|f| f.target_flags & 2 != 0).count();
            let bytes: u64 = fs
                .iter()
                .map(|f| (f.span >> 32) - (f.span & 0xffff_ffff))
                .sum();
            return format!(
                "{{\"floats\":{},\"truncated\":{},\"spelling_bytes\":{bytes}}}",
                fs.len(),
                truncated
            );
        }
        let (mut numbers, mut floats, mut normalized, mut bytes) = (0, 0, 0, 0);
        let mut i = 0;
        while i < self.raw_spans.len() {
            if self.raw_spans[i] != 6 {
                i += 1;
                continue;
            }
            let span = self.raw_spans[i + 1];
            let s = &src[(span & 0xffff_ffff) as usize..(span >> 32) as usize];
            numbers += 1;
            bytes += s.len();
            floats += usize::from(s.iter().any(|c| matches!(c, b'.' | b'e' | b'E')));
            normalized += usize::from(
                s.iter()
                    .position(|c| matches!(c, b'e' | b'E'))
                    .is_some_and(|e| s.len() - e >= 7),
            );
            i += 2;
        }
        format!(
            "{{\"numbers\":{numbers},\"floats\":{floats},\"normalization_candidates\":{normalized},\"spelling_bytes\":{bytes}}}"
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::{Arm, Engine, padded};
    #[test]
    fn compact_tape_matches_events_and_consumes_index() {
        let input =
            br#"{"x":[0,-1,18446744073709551615,1.25,true,false,null,"\uD83D\uDE03"],"x":{}}"#;
        let src = padded(input, u64::MAX, 37);
        let src = &src[37..];
        let mut p = Engine::new(Arm::Stage2O3, 3, input.len());
        let mut a = Engine::new(Arm::Rust, 3, input.len());
        assert!(p.run(src, input.len(), 0));
        assert!(a.run(src, input.len(), 0));
        assert_eq!(p.projection(), a.projection());
        // Delete the colon from the index, without changing the input bytes.
        assert!(p.run(src, input.len(), 1));
        assert_eq!(p.w.indexes[2], 4);
        p.w.indexes.copy_within(3..=p.w.nindex, 2);
        p.w.nindex -= 1;
        assert!(!p.run(src, input.len(), 2));
    }
    #[test]
    fn isolated_conversion_repeats_same_spans() {
        let input = b"[1,-0e0,18446744073709551615]";
        let src = padded(input, 0, 0);
        let mut p = Engine::new(Arm::Stage2O3, 3, input.len());
        assert!(p.run(&src, input.len(), 1));
        assert!(p.run(&src, input.len(), 4));
        p.prepare_conversion_profile();
        assert!(p.run(&src, input.len(), 5));
        let first = p.projection();
        for _ in 0..3 {
            assert!(p.run(&src, input.len(), 5));
            assert_eq!(p.projection(), first);
        }
    }
}
