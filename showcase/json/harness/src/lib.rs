//! [inferred] Common allocation, call boundary and canonical projection, specified in CONTRACT.md.
pub mod conversion;
pub mod differential;
pub mod parser;
#[cfg(test)]
mod r3_tests;
pub mod spec_dump;
mod stage2;
pub mod timing;
#[cfg(test)]
mod words_tests;
use std::{
    ffi::{CStr, c_char, c_void},
    hint::black_box,
};

pub const MAX_DEPTH: usize = 1024;
pub const MAX_BYTES: usize = 64 * 1024 * 1024;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct Event {
    pub kind: usize,
    pub a: usize,
    pub b: usize,
}
#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct Counts {
    pub indexes: usize,
    pub tape: usize,
    pub strings: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    Rust,
    Simdjson,
    LaserO3,
    LaserO0,
    Words,
    WordsSeparate,
    Stage2O3,
    Stage2NoCheck,
    Stage2Hand,
    Stage2R3,
}
impl Arm {
    pub const ALL: [Self; 10] = [
        Self::Rust,
        Self::Simdjson,
        Self::LaserO3,
        Self::LaserO0,
        Self::Words,
        Self::WordsSeparate,
        Self::Stage2O3,
        Self::Stage2NoCheck,
        Self::Stage2Hand,
        Self::Stage2R3,
    ];
    pub fn prototype(self) -> bool {
        matches!(
            self,
            Self::Stage2O3 | Self::Stage2NoCheck | Self::Stage2Hand | Self::Stage2R3
        )
    }
    pub fn supports(self, tier: usize) -> bool {
        match self {
            Self::Words | Self::WordsSeparate => tier == 2,
            Self::Stage2O3 | Self::Stage2NoCheck | Self::Stage2Hand | Self::Stage2R3 => tier == 3,
            _ => true,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Rust => "a-rust",
            Self::Simdjson => "b-simdjson",
            Self::LaserO3 => "c-o3",
            Self::LaserO0 => "c-o0",
            Self::Words => "d-words",
            Self::WordsSeparate => "d-separate",
            Self::Stage2O3 => "p-stage2",
            Self::Stage2NoCheck => "p-stage2-nocheck",
            Self::Stage2Hand => "p-stage2-hand",
            Self::Stage2R3 => "p-stage2-r3",
        }
    }
    pub fn parse(s: &str) -> Result<Self, String> {
        Self::ALL
            .into_iter()
            .find(|a| a.name() == s)
            .ok_or(format!("unknown arm {s}"))
    }
}

pub struct Workspace {
    pub indexes: Vec<u32>,
    pub tape: Vec<Event>,
    pub strings: Vec<u8>,
    pub numeric: Vec<u8>,
    pub nindex: usize,
    pub ntape: usize,
    pub nstring: usize,
}
impl Workspace {
    pub fn new(n: usize) -> Self {
        assert!(n <= MAX_BYTES);
        Self {
            indexes: vec![0; n + 3],
            tape: vec![Event::default(); n + 2],
            strings: vec![0; n + 64],
            numeric: vec![0; n + 64],
            nindex: 0,
            ntape: 0,
            nstring: 0,
        }
    }
    pub fn reset_counts(&mut self) {
        self.nindex = 0;
        self.ntape = 0;
        self.nstring = 0;
    }
    pub fn projection(&self, tier: usize) -> Vec<u8> {
        let mut out = Vec::new();
        if tier == 2 {
            for &index in &self.indexes[..self.nindex] {
                out.extend(index.to_le_bytes());
            }
        } else if tier == 3 {
            for e in &self.tape[..self.ntape] {
                out.push(e.kind as u8);
                if e.kind == 5 {
                    out.extend((e.b as u64).to_le_bytes());
                    out.extend(&self.strings[e.a..e.a + e.b]);
                } else if matches!(e.kind, 7..=9) {
                    out.extend((e.a as u64).to_le_bytes());
                } else {
                    assert!(matches!(e.kind, 1..=4 | 10..=12), "unconverted event {e:?}");
                }
            }
        }
        out
    }
}
unsafe extern "C" {
    pub fn json_stage1(src: *const u8, n: usize, index: *mut u32, scratch: *mut u64) -> usize;
    fn json_stage1_index(src: *const u8, n: usize, index: *mut u32, scratch: *mut u64) -> usize;
    fn utf8_validate(src: *const u8, n: usize) -> bool;
    pub fn json_string_scan(src: *const u8, pos: usize, limit: usize, dst: *mut u8) -> usize;
    fn json_simd_new(capacity: usize) -> *mut c_void;
    fn json_simd_free(ctx: *mut c_void);
    fn json_simd_name() -> *const c_char;
    fn json_simd_error(ctx: *mut c_void) -> *const c_char;
    fn json_simd_run(ctx: *mut c_void, src: *const u8, n: usize, tier: usize, stage: usize) -> i32;
    fn json_simd_project(
        ctx: *mut c_void,
        tier: usize,
        indexes: *mut u32,
        tape: *mut Event,
        strings: *mut u8,
    ) -> Counts;
    fn json_laser_o3(
        src: *const u8,
        n: usize,
        tier: usize,
        indexes: *mut u32,
        tape: *mut Event,
        strings: *mut u8,
        counts: *mut Counts,
    ) -> bool;
    fn json_laser_o0(
        src: *const u8,
        n: usize,
        tier: usize,
        indexes: *mut u32,
        tape: *mut Event,
        strings: *mut u8,
        counts: *mut Counts,
    ) -> bool;
}
pub struct Engine {
    pub arm: Arm,
    pub tier: usize,
    pub w: Workspace,
    ctx: *mut c_void,
    prototype: Option<stage2::Prototype>,
}
impl Engine {
    pub fn new(arm: Arm, tier: usize, n: usize) -> Self {
        assert!((1..=3).contains(&tier));
        assert!(arm.supports(tier), "arm does not implement this tier");
        let ctx = if arm == Arm::Simdjson {
            unsafe { json_simd_new(n) }
        } else {
            std::ptr::null_mut()
        };
        assert!(
            arm != Arm::Simdjson || !ctx.is_null(),
            "simdjson allocation failed"
        );
        Self {
            arm,
            tier,
            w: Workspace::new(n),
            ctx,
            prototype: arm.prototype().then(|| stage2::Prototype::new(n, arm)),
        }
    }
    // [inferred] All callers supply n+64 readable immutable bytes, even when the scalar arm reads n.
    pub fn run(&mut self, padded: &[u8], n: usize, stage: usize) -> bool {
        assert!(padded.len() >= n + 64 && self.w.strings.len() >= n + 64);
        let src = black_box(&padded[..n]);
        let valid = match self.arm {
            Arm::Words | Arm::WordsSeparate => {
                assert!(stage == 0);
                let count = unsafe {
                    if self.arm == Arm::Words {
                        json_stage1(
                            src.as_ptr(),
                            n,
                            self.w.indexes.as_mut_ptr(),
                            std::ptr::null_mut(),
                        )
                    } else if utf8_validate(src.as_ptr(), n) {
                        json_stage1_index(
                            src.as_ptr(),
                            n,
                            self.w.indexes.as_mut_ptr(),
                            std::ptr::null_mut(),
                        )
                    } else {
                        usize::MAX
                    }
                };
                self.w.nindex = if count == usize::MAX { 0 } else { count };
                count != usize::MAX
            }
            Arm::Stage2O3 | Arm::Stage2NoCheck | Arm::Stage2Hand | Arm::Stage2R3 => {
                let p = self.prototype.as_mut().unwrap();
                if stage == 6 || stage == 7 {
                    p.replay_leaf(src, &mut self.w.strings, stage == 7);
                    return true;
                }
                if stage == 5 {
                    p.convert(src, &mut self.w.numeric, true);
                    return true;
                }
                if stage != 2 && stage != 4 && !parser::index(src, &mut self.w) {
                    false
                } else if stage == 1 {
                    true
                } else {
                    p.serial(src, n, &mut self.w, self.arm)
                }
            }
            Arm::Rust => {
                if stage != 2 && !parser::index(src, &mut self.w) {
                    false
                } else if self.tier == 2 || stage == 1 {
                    true
                } else {
                    parser::serial(src, &mut self.w, self.tier == 3)
                }
            }
            Arm::Simdjson => unsafe {
                json_simd_run(self.ctx, src.as_ptr(), n, self.tier, stage) != 0
            },
            Arm::LaserO3 | Arm::LaserO0 => {
                assert!(stage == 0, "Laser profiling uses complete tiers");
                let mut c = Counts::default();
                let f = if self.arm == Arm::LaserO3 {
                    json_laser_o3
                } else {
                    json_laser_o0
                };
                let ok = unsafe {
                    f(
                        src.as_ptr(),
                        n,
                        self.tier,
                        self.w.indexes.as_mut_ptr(),
                        self.w.tape.as_mut_ptr(),
                        self.w.strings.as_mut_ptr(),
                        &mut c,
                    )
                };
                self.w.nindex = c.indexes;
                self.w.ntape = c.tape;
                self.w.nstring = c.strings;
                ok
            }
        };
        if valid && self.tier == 3 && stage != 1 && stage != 4 && self.arm != Arm::Simdjson {
            if let Some(p) = &mut self.prototype {
                p.convert(src, &mut self.w.numeric, false);
            } else {
                parser::convert_numbers_outside_claim(src, &mut self.w);
            }
        }
        black_box(valid)
    }
    pub fn projection(&mut self) -> Vec<u8> {
        if let Some(p) = &self.prototype {
            return p.projection(&self.w.strings);
        }
        if self.arm == Arm::Simdjson {
            let c = unsafe {
                json_simd_project(
                    self.ctx,
                    self.tier,
                    self.w.indexes.as_mut_ptr(),
                    self.w.tape.as_mut_ptr(),
                    self.w.strings.as_mut_ptr(),
                )
            };
            self.w.nindex = c.indexes;
            self.w.ntape = c.tape;
            self.w.nstring = c.strings;
        }
        self.w.projection(self.tier)
    }
    pub fn set_converter(&mut self, mode: conversion::Converter) {
        if let Some(p) = &mut self.prototype {
            p.converter = mode;
        }
    }
    pub fn prepare_conversion_profile(&mut self) {
        let p = self
            .prototype
            .as_mut()
            .expect("conversion profile requires prototype");
        if self.arm != Arm::Stage2R3 {
            p.raw_spans = p.tape[..p.ntape].to_vec();
        }
    }
    pub fn prepare_leaf_profile(&mut self, src: &[u8], n: usize) {
        self.prototype
            .as_mut()
            .unwrap()
            .prepare_leaf_profile(src, n, &mut self.w);
    }
    pub fn number_stats(&self, src: &[u8]) -> String {
        self.prototype
            .as_ref()
            .expect("prototype stats")
            .number_stats(src)
    }
    pub fn error(&self) -> String {
        if self.arm == Arm::Simdjson {
            unsafe {
                CStr::from_ptr(json_simd_error(self.ctx))
                    .to_string_lossy()
                    .into_owned()
            }
        } else {
            "contract refusal".into()
        }
    }
}
impl Drop for Engine {
    fn drop(&mut self) {
        if !self.ctx.is_null() {
            unsafe { json_simd_free(self.ctx) };
        }
    }
}
pub fn implementation() -> String {
    unsafe {
        CStr::from_ptr(json_simd_name())
            .to_string_lossy()
            .into_owned()
    }
}
pub fn padded(input: &[u8], seed: u64, alignment: usize) -> Vec<u8> {
    let mut out = vec![0; alignment];
    out.extend(input);
    let mut state = seed;
    for _ in 0..64 {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        out.push(if seed == 0 {
            0
        } else if seed == u64::MAX {
            255
        } else {
            (state >> 32) as u8
        });
    }
    out
}
pub fn json_string(s: &str) -> String {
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
