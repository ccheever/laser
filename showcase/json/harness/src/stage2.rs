//! [inferred] Compact prototype tape, separate conversion pass, canonical projection.
//! @ref LLP 0002.003.002#3-decisions — J3 prototype only; no proof claim
use crate::{Workspace, parser};

#[repr(C)]
#[derive(Default)]
struct Counts {
    tape: usize,
    strings: usize,
}

unsafe extern "C" {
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
}

pub(crate) struct Prototype {
    pub tape: Vec<u64>,
    pub ntape: usize,
    pub stack: Vec<u8>,
    // [inferred] Immutable span snapshot only for repeated conversion-only profiling.
    // It is prepared outside timing; complete parsing never reads or writes it.
    pub raw_spans: Vec<u64>,
}
impl Prototype {
    pub fn new(n: usize) -> Self {
        Self {
            tape: vec![0; n + 2],
            ntape: 0,
            stack: vec![0; 1024],
            raw_spans: vec![],
        }
    }
    pub fn serial(&mut self, src: &[u8], n: usize, w: &mut Workspace) -> bool {
        let mut counts = Counts::default();
        let valid = unsafe {
            json_stage2_o3(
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
                let event = parser::convert_number_outside_claim(
                    src,
                    (span & 0xffff_ffff) as usize,
                    (span >> 32) as usize,
                    scratch,
                );
                self.tape[i] = event.kind as u64;
                self.tape[i + 1] = event.a as u64;
                i += 2;
            } else {
                i += 1;
            }
        }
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
