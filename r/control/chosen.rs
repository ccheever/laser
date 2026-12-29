//! The two loops that somebody else chose, as anybody would write them in Rust. `chosen.lsrr` says what they are.
use std::slice::{from_raw_parts as lent, from_raw_parts_mut as lent_mut};

fn number(x: u64) -> Option<f64> { (x < 0xfff9 << 48).then(|| f64::from_bits(x)) }
fn bits(d: f64) -> u64 { if d.is_nan() { 0x7ff8 << 48 } else { d.to_bits() } }
fn lowest(d: f64) -> i32 {
    if !d.is_finite() { 0 } else if d.abs() < 9e18 { d as i64 as i32 } else { d.trunc().rem_euclid(4294967296.0) as u32 as i32 }
}
fn whole(d: f64) -> Option<usize> {
    let k = d as u32;
    (k as f64 == d && k < 1 << 31 && !(k == 0 && d.is_sign_negative())).then_some(k as usize)
}
fn cell(heap: &[u32], x: u64, kind: u32) -> Option<usize> {
    let at = x as u32 as usize / 4;
    (x >> 48 == 0xfffe && heap[at] & 255 == kind).then_some(at)
}
fn unpacked(w: u32) -> Option<u64> {
    match w & 7 {
        4 => Some(bits((w as i32 >> 3) as f64)),
        0 => Some(0xfffe << 48 | w as u64),
        _ => None,
    }
}
fn property(heap: &[u32], ics: &[u32], x: u64, cache: u8) -> Option<u64> {
    let at = cell(heap, x, 2)?;
    let from = 16 * cache as usize;
    let entry = ics[from..from + 16].chunks_exact(4).find(|e| e[0] == heap[at + 1])?;
    if entry[3] & 255 != 1 || entry[2] >= heap[at] >> 16 { return None }
    unpacked(heap[at + 4 + entry[2] as usize])
}
fn element(heap: &[u32], x: u64, index: u64) -> Option<u64> {
    let at = cell(heap, x, 5)?;
    let k = whole(number(index)?)?;
    let store = heap[at + 3] as usize / 4;
    if heap[at] >> 16 == 0 || k >= heap[at + 1] as usize || k >= heap[store + 2] as usize { return None }
    unpacked(heap[store + 4 + k])
}

fn interpret(code: &[u8], regs: &mut [u64], heap: &[u32], ics: &[u32], fuel: u32, out: &mut [u64]) -> u32 {
    let (mut at, mut left) = (0usize, fuel);
    let (status, value) = loop {
        let op = &code[at..];
        let r = |k: usize| op[k] as usize;
        // Where a jump goes, and whoever goes back pays for it.
        let mut jump = |k: usize| {
            let far = i16::from_le_bytes([op[k], op[k + 1]]) as isize;
            if far <= 0 { left -= 1 }
            at.wrapping_add_signed(far)
        };
        match op[0] {
            0x00 => break (0, regs[r(1)]),
            0x02 => { regs[r(1)] = regs[r(2)]; at += 3 }
            0x08 => { regs[r(1)] = bits(op[2] as i8 as f64); at += 3 }
            0x11 | 0x13 | 0x15 => {
                let (Some(a), Some(b)) = (number(regs[r(2)]), number(regs[r(3)])) else { break (2, 0) };
                regs[r(1)] = bits(match op[0] { 0x11 => a + b, 0x13 => a - b, _ => a * b });
                at += 4
            }
            0x23 => {
                let Some(a) = number(regs[r(2)]) else { break (2, 0) };
                regs[r(1)] = bits(a + op[3] as i8 as f64);
                at += 4
            }
            0x24 => {
                let Some(a) = number(regs[r(2)]) else { break (2, 0) };
                regs[r(1)] = bits((lowest(a) & op[3] as i8 as i32) as f64);
                at += 4
            }
            0x30 => { at = jump(1); if left == 0 { break (1, 0) } }
            0x35 => {
                let (Some(a), Some(b)) = (number(regs[r(1)]), number(regs[r(2)])) else { break (2, 0) };
                if a < b { at = jump(3); if left == 0 { break (1, 0) } } else { at += 5 }
            }
            0x39 => {
                let (Some(a), Some(b)) = (number(regs[r(1)]), number(regs[r(2)])) else { break (2, 0) };
                regs[r(1)] = bits(a + 1.0);
                if a + 1.0 < b { at = jump(3); if left == 0 { break (1, 0) } } else { at += 5 }
            }
            0x42 => {
                let Some(v) = property(heap, ics, regs[r(2)], op[5]) else { break (2, 0) };
                regs[r(1)] = v;
                at += 6
            }
            0x46 => {
                let Some(v) = element(heap, regs[r(2)], regs[r(3)]) else { break (2, 0) };
                regs[r(1)] = v;
                at += 4
            }
            _ => break (3, 0),
        }
    };
    out[0] = value;
    out[1] = at as u64;
    out[2] = left as u64;
    status
}

struct Heap<'a> { mem: &'a mut [u32], nursery: std::ops::Range<u32>, free: u32, limit: u32 }

impl Heap<'_> {
    fn size(&self, at: usize) -> u32 {
        match self.mem[at] & 255 {
            1 => 16,
            2 => (16 + 4 * (self.mem[at] >> 16)).next_multiple_of(8),
            3 => (16 + 4 * self.mem[at + 1]).next_multiple_of(8),
            4 => 16 + 8 * self.mem[at + 1],
            5 => 24,
            _ => (16 + self.mem[at + 3]).next_multiple_of(8),
        }
    }
    /// Where this word points to from now on.
    fn moved(&mut self, w: u32) -> Option<u32> {
        let (tag, a) = (w & 7, w & !7);
        if tag == 4 || tag >= 6 || a == 0 || !self.nursery.contains(&a) { return Some(w) }
        let from = a as usize / 4;
        if self.mem[from] & 256 != 0 { return Some(self.mem[from + 1] | tag) }
        let (size, to) = (self.size(from), self.free);
        if to as u64 + size as u64 > self.limit as u64 { return None }
        self.mem.copy_within(from..from + size as usize / 4, to as usize / 4);
        self.mem[from] |= 256;
        self.mem[from + 1] = to;
        self.free += size;
        Some(to | tag)
    }
    /// All words of a cell that may point to another one.
    fn visit(&mut self, at: usize) -> Option<()> {
        let words = match self.mem[at] & 255 {
            2 => at + 2..at + 4 + (self.mem[at] >> 16) as usize,
            3 => at + 4..at + 4 + self.mem[at + 2] as usize,
            5 => at + 2..at + 5,
            _ => return Some(()),
        };
        for i in words { self.mem[i] = self.moved(self.mem[i])? }
        Some(())
    }
    fn collect(&mut self, roots: &mut [u32], remembered: &[u32]) -> Option<u32> {
        let mut scan = self.free;
        for w in roots { *w = self.moved(*w)? }
        for &a in remembered {
            self.mem[a as usize / 4] &= !(1 << 14);
            self.visit(a as usize / 4)?;
        }
        while scan < self.free {
            self.visit(scan as usize / 4)?;
            scan += self.size(scan as usize / 4);
        }
        Some(self.free)
    }
}

#[no_mangle]
pub unsafe extern "C" fn run(code: *const u8, n: u32, regs: *mut u64, r: u32, heap: *const u32, h: u32, ics: *const u32, i: u32, fuel: u32, out: *mut u64, o: u32) -> u32 {
    interpret(lent(code, n as usize), lent_mut(regs, r as usize), lent(heap, h as usize), lent(ics, i as usize), fuel, lent_mut(out, o as usize))
}

#[no_mangle]
pub unsafe extern "C" fn collect(mem: *mut u32, m: u32, start: u32, end: u32, old_start: u32, limit: u32, roots: *mut u32, r: u32, remembered: *const u32, n: u32) -> u32 {
    Heap { mem: lent_mut(mem, m as usize), nursery: start..end, free: old_start, limit }.collect(lent_mut(roots, r as usize), lent(remembered, n as usize)).unwrap_or(0)
}
