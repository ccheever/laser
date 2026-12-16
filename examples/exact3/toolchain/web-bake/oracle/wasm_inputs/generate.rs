// The module generator of wasm_inputs.rs: type-directed random modules,
// NaN probes, wasmi's limit-testing functions and byte mutation.
// Included into wasm_inputs.rs, whose constants and helpers it uses.

// A NaN with a random sign, payload and quiet bit.
fn nan_bits(r: &mut Rng, wide: bool) -> u64 {
    let sign = r.below(2);
    if wide {
        let pay = 1 + r.below((1 << 51) - 1) | (r.below(2) << 51);
        sign << 63 | 0x7ff0000000000000 | pay
    } else {
        let pay = 1 + r.below((1 << 22) - 1) | (r.below(2) << 22);
        sign << 31 | 0x7f800000 | pay
    }
}

#[derive(Clone)]
struct Label {
    lp: bool,
    results: Vec<u8>,
}

struct Gen {
    r: Rng,
    bits: bool,
    types: Vec<(Vec<u8>, Vec<u8>)>,
    funcs: Vec<u32>,
    globals: Vec<(u8, bool)>,
    tables: Vec<(u8, u32, u32)>,
    nelem: u32,
    ndata: u32,
    pages: u32,
    declared: Vec<u32>,
    cur: u32,
    locals: Vec<u8>,
    counters: u32,
    loops: u32,
    labels: Vec<Label>,
    c: Vec<u8>,
    depth: u32,
    budget: i32,
    runaway: bool,
    // (function, f64, operator, form, immediate) of a NaN helper
    nan_helper: Option<(u32, bool, u8, u8, u64)>,
}

const NUM: [u8; 4] = [I32, I64, F32, F64];

impl Gen {
    fn emit(&mut self, b: u8) {
        self.c.push(b);
    }
    fn u(&mut self, x: u64) {
        uleb(&mut self.c, x);
    }
    fn memarg(&mut self, natural: u32) {
        let align = if self.r.chance(1, 20) { self.r.below(natural as u64 + 1) as u32 } else { natural };
        self.u(align as u64);
        let off = match self.r.below(60) {
            0 => self.r.below(1 << 20),
            1 => self.pages as u64 * 65536 - self.r.below(16),
            _ => self.r.below(64),
        };
        self.u(off);
    }
    fn i32c(&mut self, v: i32) {
        self.emit(0x41);
        sleb(&mut self.c, v as i64);
    }
    // A float operator on two NaNs (one in eight times a NaN and a number),
    // each operand an immediate or a select wasmi cannot fold, stored and
    // classified into the reply byte: 1 for the left operand quieted, 2 for
    // the right, 0 otherwise. A select leaves its result in wasmi's
    // accumulator register, and for add, mul, min and max wasmi orders the
    // operands by register, slot and immediate; which NaN its handler
    // then returns is how that handler was compiled, not a rule K can
    // follow (BLOCKERS.md, WORKAROUNDS R4). For those the byte is 1 when
    // the result is a NaN: compared by class.
    fn fconst(&mut self, wide: bool, v: u64) {
        if wide {
            self.emit(0x44);
            self.c.extend_from_slice(&v.to_le_bytes());
        } else {
            self.emit(0x43);
            self.c.extend_from_slice(&(v as u32).to_le_bytes());
        }
    }
    fn nan_probe(&mut self) {
        NAN_PROBES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let quietbit = |wide: bool| if wide { 1u64 << 51 } else { 1 << 22 };
        let mut wide = self.r.chance(1, 2);
        let mut k = self.r.below(6) as u8;
        let mut reg = false;
        let mut called = false;
        let mut quiet = [0u64; 2];
        self.i32c(256);
        if let Some((f, w, kk, form, imm)) = self.nan_helper.filter(|_| self.r.chance(1, 2)) {
            // Both NaNs reach the helper as parameters: slots in its frame.
            wide = w;
            k = kk;
            let x = nan_bits(&mut self.r, wide);
            let y = nan_bits(&mut self.r, wide);
            self.fconst(wide, x);
            self.fconst(wide, y);
            self.emit(0x10);
            self.u(f as u64);
            called = true;
            quiet = match form {
                0 => [x, y],
                2 => [imm, y],
                _ => [x, imm],
            };
            for q in quiet.iter_mut() {
                *q |= quietbit(wide);
            }
        } else {
            for q in quiet.iter_mut() {
                let x = if self.r.chance(7, 8) { nan_bits(&mut self.r, wide) } else if wide { 1.5f64.to_bits() } else { 1.5f32.to_bits() as u64 };
                *q = x | quietbit(wide);
                self.fconst(wide, x);
                if self.r.chance(1, 2) {
                    // The select's arms differ only in the quiet bit, so either
                    // one quiets to the same value whatever the condition.
                    reg = true;
                    let top = if wide { 0x7ff0000000000000 } else { 0x7f800000 };
                    let y = if x & top == top { x ^ quietbit(wide) } else { x ^ 1 };
                    self.fconst(wide, y);
                    self.emit(0x20);
                    self.u(0);
                    self.emit(0x1b);
                }
            }
        }
        let op = k + if wide { 0xa0 } else { 0x92 };
        let commutative = k == 0 || k == 2 || k == 4 || k == 5;
        if !called {
            self.emit(op);
        }
        self.emit(if wide { 0x39 } else { 0x38 });
        self.u(0);
        self.u(0);
        self.i32c(1);
        if commutative && reg {
            // By class: 1 when the stored result is a NaN.
            for _ in 0..2 {
                self.i32c(256);
                self.emit(if wide { 0x2b } else { 0x2a });
                self.u(0);
                self.u(0);
            }
            self.emit(if wide { 0x62 } else { 0x5c });
        } else {
            for (k, q) in quiet.iter().enumerate() {
                self.i32c(256);
                if wide {
                    self.emit(0x29);
                    self.u(0);
                    self.u(0);
                    self.emit(0x42);
                    sleb(&mut self.c, *q as i64);
                    self.emit(0x51);
                } else {
                    self.emit(0x28);
                    self.u(0);
                    self.u(0);
                    self.emit(0x41);
                    sleb(&mut self.c, *q as u32 as i32 as i64);
                    self.emit(0x46);
                }
                if k == 1 {
                    self.i32c(2);
                    self.emit(0x6c);
                    self.emit(0x6a);
                }
            }
        }
        self.emit(0x3a);
        self.u(0);
        self.u(0);
        self.emit(0x42);
        sleb(&mut self.c, 8589934592);
    }
    fn addr(&mut self) {
        match self.r.below(60) {
            0..=57 => {
                let v = 8 + self.r.below(4000) as i32;
                self.i32c(v)
            }
            58 => {
                let v = (self.pages as i64 * 65536 - self.r.below(12) as i64) as i32;
                self.i32c(v)
            }
            _ => self.expr(I32),
        }
    }
    fn konst(&mut self, t: u8) {
        match t {
            I32 => {
                let v = match self.r.below(6) {
                    0 => self.r.pick(&[0, 1, -1, i32::MIN, i32::MAX, 31, 32, 255, 65536]),
                    1 => self.r.next() as i32,
                    _ => self.r.below(40) as i32 - 8,
                };
                self.i32c(v)
            }
            I64 => {
                self.emit(0x42);
                let v = match self.r.below(6) {
                    0 => self.r.pick(&[0, 1, -1, i64::MIN, i64::MAX, 63, 64, 1 << 32, 8589934592]),
                    1 => self.r.next() as i64,
                    _ => self.r.below(40) as i64 - 8,
                };
                sleb(&mut self.c, v)
            }
            F32 => {
                self.emit(0x43);
                let v = match self.r.below(4) {
                    0 => self.r.pick(&[0u32, 0x80000000, 0x7fc00000, 0x7fa00001, 0xffc00000, 0x7f800000, 0xff800000, 0x00000001, 0x4f000000, 0xcf000000, 0x5f000000, 0x3f000000, 0x7f7fffff, 0xcf000001]),
                    1 => self.r.next() as u32,
                    _ => ((self.r.below(200) as f32 - 100.0) / 4.0).to_bits(),
                };
                self.c.extend_from_slice(&v.to_le_bytes())
            }
            _ => {
                self.emit(0x44);
                let v = match self.r.below(4) {
                    0 => self.r.pick(&[0u64, 0x8000000000000000, 0x7ff8000000000000, 0x7ff4000000000001, 0xfff8000000000000, 0x7ff0000000000000, 0xfff0000000000000, 1, 0x41e0000000000000, 0xc1e0000000200000, 0x43e0000000000000, 0xc3e0000000000000, 0x41f0000000000000, 0x3fe0000000000000]),
                    1 => self.r.next(),
                    _ => ((self.r.below(200) as f64 - 100.0) / 4.0).to_bits(),
                };
                self.c.extend_from_slice(&v.to_le_bytes())
            }
        }
    }
    fn leaf(&mut self, t: u8) {
        let locals: Vec<u32> = (0..self.locals.len() as u32).filter(|&i| self.locals[i as usize] == t).collect();
        let globals: Vec<u32> = (0..self.globals.len() as u32).filter(|&i| self.globals[i as usize].0 == t).collect();
        match self.r.below(4) {
            0 | 1 if !locals.is_empty() => {
                let l = self.r.pick(&locals);
                self.emit(0x20);
                self.u(l as u64)
            }
            2 if !globals.is_empty() => {
                let g = self.r.pick(&globals);
                self.emit(0x23);
                self.u(g as u64)
            }
            _ => match t {
                FUNCREF => {
                    if !self.declared.is_empty() && self.r.chance(1, 2) {
                        let f = self.r.pick(&self.declared.clone());
                        self.emit(0xd2);
                        self.u(f as u64)
                    } else {
                        self.emit(0xd0);
                        self.emit(FUNCREF)
                    }
                }
                EXTERNREF => {
                    self.emit(0xd0);
                    self.emit(EXTERNREF)
                }
                _ => self.konst(t),
            },
        }
    }
    fn callee(&mut self, results: Option<&[u8]>) -> Option<u32> {
        // Calls go to later helpers, keeping the call graph acyclic, and
        // rarely sit in loops, keeping the work far below the fuel.
        if self.loops > 0 && !self.r.chance(1, 20) {
            return None;
        }
        let first = (self.cur + 1).max(4);
        let opts: Vec<u32> = (first..self.funcs.len() as u32)
            .filter(|&f| results.map_or(true, |r| self.types[self.funcs[f as usize] as usize].1 == r))
            .collect();
        if opts.is_empty() { None } else { Some(self.r.pick(&opts)) }
    }
    fn args(&mut self, ty: u32) {
        for p in self.types[ty as usize].0.clone() {
            self.expr(p);
        }
    }
    fn label_of(&mut self, want: Option<&[u8]>) -> Option<u32> {
        // Branch targets: blocks and ifs, never loops (no unbounded
        // back edges), or the function label.
        let n = self.labels.len();
        let opts: Vec<u32> = (0..n)
            .filter(|&i| !self.labels[i].lp && want.map_or(true, |w| self.labels[i].results == w))
            .map(|i| (n - 1 - i) as u32)
            .collect();
        if opts.is_empty() { None } else { Some(self.r.pick(&opts)) }
    }
    fn branch_values(&mut self, depth: u32) {
        let n = self.labels.len();
        for t in self.labels[n - 1 - depth as usize].results.clone() {
            self.expr(t);
        }
    }
    fn expr(&mut self, t: u8) {
        self.budget -= 1;
        if self.depth > 6 || self.budget < 0 || self.r.chance(1, 4) {
            return self.leaf(t);
        }
        self.depth += 1;
        let k = self.r.below(16);
        match (t, k) {
            (FUNCREF, 0..=3) if !self.tables.is_empty() => {
                let ts: Vec<u32> = (0..self.tables.len() as u32).filter(|&i| self.tables[i as usize].0 == FUNCREF).collect();
                if ts.is_empty() {
                    self.leaf(t)
                } else {
                    let tb = self.r.pick(&ts);
                    self.expr(I32);
                    self.emit(0x25);
                    self.u(tb as u64)
                }
            }
            (FUNCREF | EXTERNREF, 4) => {
                self.expr(t);
                self.expr(t);
                self.expr(I32);
                self.emit(0x1c);
                self.emit(1);
                self.emit(t)
            }
            (FUNCREF | EXTERNREF, _) => self.leaf(t),
            (_, 0) => {
                // unary
                let ops: &[u8] = match t {
                    I32 => &[0x67, 0x68, 0x69, 0xc0, 0xc1],
                    I64 => &[0x79, 0x7a, 0x7b, 0xc2, 0xc3, 0xc4],
                    F32 => &[0x8b, 0x8c, 0x8d, 0x8e, 0x8f, 0x90, 0x91],
                    _ => &[0x99, 0x9a, 0x9b, 0x9c, 0x9d, 0x9e, 0x9f],
                };
                self.expr(t);
                let op = self.r.pick(ops);
                self.emit(op)
            }
            (_, 1 | 2 | 3) => {
                let (lo, hi): (u8, u8) = match t {
                    I32 => (0x6a, 0x78),
                    I64 => (0x7c, 0x8a),
                    F32 => (0x92, 0x98),
                    _ => (0xa0, 0xa6),
                };
                self.expr(t);
                self.expr(t);
                let op = lo + self.r.below((hi - lo) as u64 + 1) as u8;
                self.emit(op)
            }
            (I32, 4) => {
                // comparisons
                let s = self.r.pick(&NUM);
                let (lo, hi): (u8, u8) = match s {
                    I32 => (0x46, 0x4f),
                    I64 => (0x51, 0x5a),
                    F32 => (0x5b, 0x60),
                    _ => (0x61, 0x66),
                };
                self.expr(s);
                self.expr(s);
                let op = lo + self.r.below((hi - lo) as u64 + 1) as u8;
                self.emit(op)
            }
            (I32, 5) => {
                let s = self.r.pick(&[I32, I64, FUNCREF]);
                self.expr(s);
                self.emit(match s { I32 => 0x45, I64 => 0x50, _ => 0xd1 })
            }
            (_, 6) => {
                // conversions into t
                let (src, op): (u8, u8) = match t {
                    I32 => self.r.pick(&[(I64, 0xa7), (F32, 0xa8), (F32, 0xa9), (F64, 0xaa), (F64, 0xab), (F32, 0xbc)]),
                    I64 => self.r.pick(&[(I32, 0xac), (I32, 0xad), (F32, 0xae), (F32, 0xaf), (F64, 0xb0), (F64, 0xb1), (F64, 0xbd)]),
                    F32 => self.r.pick(&[(I32, 0xb2), (I32, 0xb3), (I64, 0xb4), (I64, 0xb5), (F64, 0xb6), (I32, 0xbe)]),
                    _ => self.r.pick(&[(I32, 0xb7), (I32, 0xb8), (I64, 0xb9), (I64, 0xba), (F32, 0xbb), (I64, 0xbf)]),
                };
                if (op == 0xbc || op == 0xbd) && !self.bits {
                    self.leaf(t)
                } else {
                    self.expr(src);
                    self.emit(op)
                }
            }
            (I32 | I64, 7) => {
                // saturating truncation
                let src = self.r.pick(&[F32, F64]);
                self.expr(src);
                self.emit(0xfc);
                let base = if t == I32 { 0 } else { 4 };
                let k = base + if src == F64 { 2 } else { 0 } + self.r.below(2);
                self.u(k)
            }
            (_, 8) => {
                // loads
                let ops: &[(u8, u32)] = match t {
                    I32 => &[(0x28, 2), (0x2c, 0), (0x2d, 0), (0x2e, 1), (0x2f, 1)],
                    I64 => &[(0x29, 3), (0x30, 0), (0x31, 0), (0x32, 1), (0x33, 1), (0x34, 2), (0x35, 2)],
                    F32 => &[(0x2a, 2)],
                    _ => &[(0x2b, 3)],
                };
                let (op, a) = self.r.pick(ops);
                self.addr();
                self.emit(op);
                self.memarg(a)
            }
            (_, 9) => {
                // select
                self.expr(t);
                self.expr(t);
                self.expr(I32);
                if self.r.chance(1, 3) {
                    self.emit(0x1c);
                    self.emit(1);
                    self.emit(t)
                } else {
                    self.emit(0x1b)
                }
            }
            (_, 10) => {
                // if with a result
                self.expr(I32);
                self.emit(0x04);
                self.emit(t);
                self.labels.push(Label { lp: false, results: vec![t] });
                self.stmts(2);
                self.expr(t);
                // An if with a result and no else is invalid; keep a few.
                if !self.r.chance(1, 50) {
                    self.emit(0x05);
                    self.stmts(2);
                    self.expr(t);
                }
                self.labels.pop();
                self.emit(0x0b)
            }
            (_, 11) => {
                // block with a result and an early exit
                self.emit(0x02);
                self.emit(t);
                self.labels.push(Label { lp: false, results: vec![t] });
                self.stmts(3);
                self.expr(t);
                self.labels.pop();
                self.emit(0x0b)
            }
            (_, 12) => {
                match self.callee(Some(&[t])) {
                    Some(f) => {
                        let ty = self.funcs[f as usize];
                        self.args(ty);
                        self.emit(0x10);
                        self.u(f as u64)
                    }
                    None => self.leaf(t),
                }
            }
            (_, 13) if self.indirect_ok() && self.r.chance(1, 2) => {
                let ty = self.r.below(self.types.len() as u64) as u32;
                if self.types[ty as usize].1 != [t] {
                    self.leaf(t)
                } else {
                    self.args(ty);
                    if self.r.chance(4, 5) {
                        let v = { let extra = u64::from(self.r.chance(1, 8)); self.r.below(self.tables[0].1 as u64 + extra) as i32 };
                        self.i32c(v)
                    } else {
                        self.expr(I32)
                    }
                    self.emit(0x11);
                    self.u(ty as u64);
                    self.u(0)
                }
            }
            (I32, 14) => {
                match self.r.below(4) {
                    0 => {
                        self.emit(0x3f);
                        self.emit(0)
                    }
                    1 => {
                        let v = self.r.pick(&[0, 1, 2, 3, -1, 65536]);
                        if self.r.chance(1, 2) { self.i32c(v) } else { self.expr(I32) }
                        self.emit(0x40);
                        self.emit(0)
                    }
                    _ if !self.tables.is_empty() => {
                        let tb = self.r.below(self.tables.len() as u64) as u32;
                        if self.r.chance(1, 2) {
                            self.emit(0xfc);
                            self.u(16);
                            self.u(tb as u64)
                        } else {
                            let rt = self.tables[tb as usize].0;
                            self.expr(rt);
                            let v = self.r.pick(&[0, 1, 2, -1, 1 << 20]);
                            self.i32c(v);
                            self.emit(0xfc);
                            self.u(15);
                            self.u(tb as u64)
                        }
                    }
                    _ => self.leaf(t),
                }
            }
            (_, 15) if self.r.chance(1, 3) => {
                // br as a value (unreachable afterwards)
                match self.label_of(None) {
                    Some(d) => {
                        self.branch_values(d);
                        self.emit(0x0c);
                        self.u(d as u64)
                    }
                    None => self.leaf(t),
                }
            }
            _ => self.leaf(t),
        }
        self.depth -= 1;
    }
    fn stmts(&mut self, max: u64) {
        let n = self.r.below(max + 1);
        for _ in 0..n {
            if self.budget < 0 {
                break;
            }
            if self.stmt() {
                break;
            }
        }
    }
    // Returns true when the statement ends the block (br, return, unreachable).
    fn stmt(&mut self) -> bool {
        self.budget -= 1;
        self.depth += 1;
        let mut ends = false;
        match self.r.below(24) {
            0 | 1 => {
                let l = self.r.below(self.locals.len() as u64) as u32;
                if l >= self.counters_start() && l < self.counters_start() + self.counters {
                    // loop counters are written only by their loops
                } else {
                    let t = self.locals[l as usize];
                    self.expr(t);
                    if self.r.chance(1, 3) {
                        self.emit(0x22);
                        self.u(l as u64);
                        self.emit(0x1a)
                    } else {
                        self.emit(0x21);
                        self.u(l as u64)
                    }
                }
            }
            2 => {
                let gs: Vec<u32> = (0..self.globals.len() as u32).filter(|&g| self.globals[g as usize].1).collect();
                if !gs.is_empty() {
                    let g = self.r.pick(&gs);
                    let t = self.globals[g as usize].0;
                    self.expr(t);
                    self.emit(0x24);
                    self.u(g as u64)
                }
            }
            3 | 4 => {
                let ops: &[(u8, u8, u32)] = &[(0x36, I32, 2), (0x37, I64, 3), (0x38, F32, 2), (0x39, F64, 3), (0x3a, I32, 0), (0x3b, I32, 1), (0x3c, I64, 0), (0x3d, I64, 1), (0x3e, I64, 2)];
                let (op, t, a) = self.r.pick(ops);
                if (op == 0x38 || op == 0x39) && !self.bits {
                } else {
                    self.addr();
                    self.expr(t);
                    self.emit(op);
                    self.memarg(a)
                }
            }
            5 => {
                let t = self.r.pick(&[I32, I64, F32, F64, FUNCREF]);
                self.expr(t);
                self.emit(0x1a)
            }
            6 => {
                self.emit(0x02);
                self.emit(0x40);
                self.labels.push(Label { lp: false, results: vec![] });
                self.stmts(4);
                self.labels.pop();
                self.emit(0x0b)
            }
            7 => {
                self.expr(I32);
                self.emit(0x04);
                self.emit(0x40);
                self.labels.push(Label { lp: false, results: vec![] });
                self.stmts(3);
                if self.r.chance(1, 2) {
                    self.emit(0x05);
                    self.stmts(3);
                }
                self.labels.pop();
                self.emit(0x0b)
            }
            8 | 9 => {
                // a bounded loop: its own counter, decremented each pass
                if self.counters < 2 {
                    let c = self.counters_start() + self.counters;
                    self.counters += 1;
                    let n = 1 + self.r.below(6) as i32 + if self.r.chance(1, 400) { 3000 } else { 0 };
                    self.i32c(n);
                    self.emit(0x21);
                    self.u(c as u64);
                    self.emit(0x03);
                    self.emit(0x40);
                    self.labels.push(Label { lp: true, results: vec![] });
                    self.loops += 1;
                    self.stmts(4);
                    self.loops -= 1;
                    self.emit(0x20);
                    self.u(c as u64);
                    self.i32c(1);
                    self.emit(0x6b);
                    self.emit(0x22);
                    self.u(c as u64);
                    self.emit(0x0d);
                    self.u(0);
                    self.labels.pop();
                    self.emit(0x0b);
                    self.counters -= 1;
                }
            }
            10 => {
                // br_if with the label's values, then drop them
                if let Some(d) = self.label_of(None) {
                    let res = self.labels[self.labels.len() - 1 - d as usize].results.clone();
                    self.branch_values(d);
                    self.expr(I32);
                    self.emit(0x0d);
                    self.u(d as u64);
                    for _ in res {
                        self.emit(0x1a)
                    }
                }
            }
            11 if self.r.chance(1, 3) => {
                if let Some(d) = self.label_of(None) {
                    self.branch_values(d);
                    self.emit(0x0c);
                    self.u(d as u64);
                    ends = true
                }
            }
            12 if self.r.chance(1, 2) => {
                // br_table over labels with the same results
                if let Some(d) = self.label_of(None) {
                    let res = self.labels[self.labels.len() - 1 - d as usize].results.clone();
                    let n = self.r.below(4);
                    let targets: Vec<u32> = (0..n).map(|_| self.label_of(Some(&res)).unwrap()).collect();
                    self.branch_values(d);
                    if self.r.chance(1, 2) {
                        let v = self.r.below(n + 2) as i32;
                        self.i32c(v)
                    } else {
                        self.expr(I32)
                    }
                    self.emit(0x0e);
                    self.u(n);
                    for t in targets {
                        self.u(t as u64)
                    }
                    self.u(d as u64);
                    ends = true
                }
            }
            13 => {
                if let Some(f) = self.callee(None) {
                    let ty = self.funcs[f as usize];
                    self.args(ty);
                    self.emit(0x10);
                    self.u(f as u64);
                    for _ in 0..self.types[ty as usize].1.len() {
                        self.emit(0x1a)
                    }
                }
            }
            14 => {
                // bulk memory
                match self.r.below(4) {
                    0 => {
                        self.addr();
                        self.expr(I32);
                        let n = self.r.pick(&[0, 1, 7, 64, 65, 4096]);
                        self.i32c(n);
                        self.emit(0xfc);
                        self.u(11);
                        self.emit(0)
                    }
                    1 => {
                        self.addr();
                        self.addr();
                        let n = self.r.pick(&[0, 1, 7, 64, 130, 0, 1, 7, 64, 130, 70000]);
                        self.i32c(n);
                        self.emit(0xfc);
                        self.u(10);
                        self.emit(0);
                        self.emit(0)
                    }
                    2 if self.ndata > 0 => {
                        self.addr();
                        let s = self.r.below(4) as i32;
                        self.i32c(s);
                        let n = self.r.below(6) as i32;
                        self.i32c(n);
                        self.emit(0xfc);
                        self.u(8);
                        let d = self.r.below(self.ndata as u64);
                        self.u(d);
                        self.emit(0)
                    }
                    _ if self.ndata > 0 => {
                        self.emit(0xfc);
                        self.u(9);
                        let d = self.r.below(self.ndata as u64);
                        self.u(d)
                    }
                    _ => {}
                }
            }
            15 if !self.tables.is_empty() => {
                let tb = self.r.below(self.tables.len() as u64) as u32;
                let rt = self.tables[tb as usize].0;
                let size = self.tables[tb as usize].1 as i32;
                match self.r.below(5) {
                    0 => {
                        let extra = 1 + u64::from(self.r.chance(1, 8));
                        let i = self.r.below(size as u64 + extra) as i32;
                        self.i32c(i);
                        self.expr(rt);
                        self.emit(0x26);
                        self.u(tb as u64)
                    }
                    1 => {
                        let i = self.r.below(size as u64 + 1) as i32;
                        self.i32c(i);
                        self.expr(rt);
                        let n = self.r.below(4) as i32;
                        self.i32c(n);
                        self.emit(0xfc);
                        self.u(17);
                        self.u(tb as u64)
                    }
                    2 => {
                        let src = self.r.below(self.tables.len() as u64) as u32;
                        if self.tables[src as usize].0 == rt {
                            let a = self.r.below(size as u64 + 1) as i32;
                            let b = self.r.below(3) as i32;
                            let n = self.r.below(3) as i32;
                            self.i32c(a);
                            self.i32c(b);
                            self.i32c(n);
                            self.emit(0xfc);
                            self.u(14);
                            self.u(tb as u64);
                            self.u(src as u64)
                        }
                    }
                    3 if self.nelem > 0 && rt == FUNCREF => {
                        let a = self.r.below(size as u64 + 1) as i32;
                        let b = self.r.below(3) as i32;
                        let n = self.r.below(3) as i32;
                        self.i32c(a);
                        self.i32c(b);
                        self.i32c(n);
                        self.emit(0xfc);
                        self.u(12);
                        let e = self.r.below(self.nelem as u64);
                        self.u(e);
                        self.u(tb as u64)
                    }
                    _ if self.nelem > 0 => {
                        self.emit(0xfc);
                        self.u(13);
                        let e = self.r.below(self.nelem as u64);
                        self.u(e)
                    }
                    _ => {}
                }
            }
            16 if self.r.chance(1, 8) => {
                self.emit(0x00);
                ends = true
            }
            17 if self.r.chance(1, 6) => {
                // return with the function's results
                let res = self.labels[0].results.clone();
                for t in res {
                    self.expr(t)
                }
                self.emit(0x0f);
                ends = true
            }
            18 if self.r.chance(1, 4) && self.indirect_ok() => {
                let ty = self.r.below(self.types.len() as u64) as u32;
                self.args(ty);
                let v = { let extra = u64::from(self.r.chance(1, 8)); self.r.below(self.tables[0].1 as u64 + extra) as i32 };
                self.i32c(v);
                self.emit(0x11);
                self.u(ty as u64);
                self.u(0);
                for _ in 0..self.types[ty as usize].1.len() {
                    self.emit(0x1a)
                }
            }
            19 if self.r.chance(1, 3) => {
                // multi-value block from the type section
                let ty = self.types.iter().position(|t| t.0.is_empty() && t.1.len() == 2);
                if let Some(ty) = ty {
                    let res = self.types[ty].1.clone();
                    self.emit(0x02);
                    sleb(&mut self.c, ty as i64);
                    self.labels.push(Label { lp: false, results: res.clone() });
                    self.stmts(2);
                    for t in &res {
                        self.expr(*t)
                    }
                    self.labels.pop();
                    self.emit(0x0b);
                    for _ in res {
                        self.emit(0x1a)
                    }
                }
            }
            20 if self.runaway && self.r.chance(1, 4) => {
                self.emit(0x03);
                self.emit(0x40);
                self.emit(0x0c);
                self.emit(0);
                self.emit(0x0b)
            }
            21 if self.runaway && self.r.chance(1, 4) => {
                // unbounded recursion
                self.emit(0x10);
                let f = self.cur;
                self.u(f as u64);
                for _ in 0..self.types[self.funcs[f as usize] as usize].1.len() {
                    self.emit(0x1a)
                }
            }
            _ => self.emit(0x01),
        }
        self.depth -= 1;
        ends
    }
    // call_indirect from the exports, outside loops: table entries are
    // helpers, so the call graph stays acyclic.
    fn indirect_ok(&self) -> bool {
        !self.tables.is_empty() && self.tables[0].0 == FUNCREF && self.cur < 4 && self.loops == 0
    }
    fn counters_start(&self) -> u32 {
        self.types[self.funcs[self.cur as usize] as usize].0.len() as u32
    }
    fn body(&mut self, f: u32, tail: &dyn Fn(&mut Gen)) -> Vec<u8> {
        self.cur = f;
        let (params, results) = self.types[self.funcs[f as usize] as usize].clone();
        let mut extra = vec![I32; 4];
        for _ in 0..self.r.below(4) {
            let t = self.r.pick(&[I32, I64, F32, F64, FUNCREF]);
            extra.push(t);
        }
        self.locals = params.clone();
        self.locals.extend_from_slice(&extra);
        self.counters = 0;
        self.loops = 0;
        self.labels = vec![Label { lp: false, results: results.clone() }];
        self.c.clear();
        self.depth = 0;
        self.budget = self.r.below(60) as i32 + 4;
        // locals: one group per entry
        uleb(&mut self.c, extra.len() as u64);
        for t in &extra {
            self.c.push(1);
            self.c.push(*t);
        }
        self.stmts(8);
        self.budget = 6;
        tail(self);
        self.emit(0x0b);
        let mut out = Vec::new();
        uleb(&mut out, self.c.len() as u64);
        out.extend_from_slice(&self.c);
        out
    }
}

fn module(r: &mut Rng, bits: bool) -> Vec<u8> {
    let mut g = Gen {
        r: Rng(r.next()),
        bits,
        types: vec![
            (vec![], vec![I32]),
            (vec![I32], vec![I32]),
            (vec![I32, I32], vec![]),
            (vec![I32, I32, I32], vec![I64]),
            (vec![], vec![I32, I64]),
        ],
        funcs: vec![0, 1, 2, 3],
        globals: vec![],
        tables: vec![],
        nelem: 0,
        ndata: 0,
        pages: 1,
        declared: vec![],
        cur: 0,
        locals: vec![],
        counters: 0,
        loops: 0,
        labels: vec![],
        c: vec![],
        depth: 0,
        budget: 0,
        runaway: false,
        nan_helper: None,
    };
    g.runaway = g.r.chance(1, 200);
    // signature faults for get_typed_func
    if g.r.chance(1, 60) {
        let i = g.r.below(4) as usize;
        let alt = g.r.below(5) as usize;
        g.types[i] = match alt {
            0 => (vec![I32, I32], vec![I32]),
            1 => (vec![I64], vec![I32]),
            2 => (vec![I32], vec![I32, I32]),
            3 => (vec![I32], vec![I64]),
            _ => (vec![], vec![]),
        };
    }
    for _ in 0..g.r.below(4) {
        let np = g.r.below(4);
        let nr = g.r.below(3);
        let p = (0..np).map(|_| g.r.pick(&NUM)).collect();
        let res = (0..nr).map(|_| g.r.pick(&NUM)).collect();
        g.types.push((p, res));
    }
    for _ in 0..g.r.below(5) {
        let t = g.r.below(g.types.len() as u64) as u32;
        g.funcs.push(t);
    }
    let nf = g.funcs.len() as u32;
    if g.r.chance(5, 6) {
        let min = if g.r.chance(1, 10) { 0 } else { 1 + g.r.below(4) as u32 };
        let max = min + g.r.below(4) as u32;
        g.tables.push((FUNCREF, min, max));
        if g.r.chance(1, 5) {
            let rt = g.r.pick(&[FUNCREF, EXTERNREF]);
            g.tables.push((rt, 1, 2));
        }
    }
    g.pages = if g.r.chance(1, 20) { 2 } else { 1 };
    let max_pages = g.pages + g.r.below(3) as u32;
    for _ in 0..g.r.below(4) {
        let t = g.r.pick(&[I32, I64, F32, F64, FUNCREF]);
        let m = g.r.chance(2, 3);
        g.globals.push((t, m));
    }
    // element segments: (mode, table, offset, funcs)
    let mut elems = Vec::new();
    if !g.tables.is_empty() && g.tables[0].0 == FUNCREF {
        for _ in 0..g.r.below(3) {
            let mode = g.r.below(3);
            let n = g.r.below(3) as u32;
            let fs: Vec<u32> = (0..n)
                .filter_map(|_| if nf > 4 { Some(4 + g.r.below((nf - 4) as u64) as u32) } else if g.r.chance(1, 50) { Some(3) } else { None })
                .collect();
            let size = g.tables[0].1;
            let off = if g.r.chance(1, 30) { size + 1 } else { g.r.below(size.saturating_sub(n) as u64 + 1) as u32 };
            g.declared.extend_from_slice(&fs);
            elems.push((mode, off, fs));
        }
    }
    g.nelem = elems.len() as u32;
    let mut datas = Vec::new();
    for _ in 0..g.r.below(3) {
        let active = g.r.chance(1, 2);
        let len = g.r.below(6) as usize;
        let bytes: Vec<u8> = (0..len).map(|_| g.r.next() as u8).collect();
        let off = if g.r.chance(1, 30) { g.pages * 65536 - 2 } else { 16 + g.r.below(100) as u32 };
        datas.push((active, off, bytes));
    }
    // the reply cell at 0
    datas.insert(0, (true, 0, vec![1, 0]));
    g.ndata = datas.len() as u32;

    // Rare functions at wasmi's translation and stack limits: one with
    // about 30,000 locals and a deep operand stack (slot and local
    // limits), one recursing with a large frame (value stack cells).
    let mut specials: Vec<(u32, Option<i32>, Vec<u8>)> = Vec::new();
    if g.r.chance(1, 400) {
        let locals = 29_990 + g.r.below(21) as u32;
        let pushes = g.r.below(6000) as u32;
        let mut c = vec![1];
        uleb(&mut c, locals as u64);
        c.push(I32);
        for _ in 0..pushes.max(1) {
            c.extend_from_slice(&[0x41, 1]);
        }
        for _ in 1..pushes.max(1) {
            c.push(0x6a);
        }
        c.push(0x0b);
        g.types.push((vec![], vec![I32]));
        specials.push((g.types.len() as u32 - 1, None, c));
    }
    if g.r.chance(1, 300) {
        let locals = 100 + g.r.below(3000) as u32;
        let depth = 20 + g.r.below(1100) as i32;
        let me = nf + specials.len() as u32;
        let mut c = vec![1];
        uleb(&mut c, locals as u64);
        c.push(I64);
        c.extend_from_slice(&[0x20, 0, 0x45, 0x04, I32, 0x41, 0, 0x05, 0x20, 0, 0x41, 1, 0x6b, 0x10]);
        uleb(&mut c, me as u64);
        c.extend_from_slice(&[0x0b, 0x0b]);
        g.types.push((vec![I32], vec![I32]));
        specials.push((g.types.len() as u32 - 1, Some(depth), c));
    }
    let calls: Vec<(u32, Option<i32>)> = specials.iter().enumerate().map(|(i, s)| (nf + i as u32, s.1)).collect();
    if bits && g.r.chance(1, 4) {
        // NaN helper (T, T) -> T: two parameters, a parameter and an
        // immediate on either side (forms 0, 3 and 2 of num.lsrk).
        let wide = g.r.chance(1, 2);
        let k = g.r.below(6) as u8;
        let form = g.r.pick(&[0u8, 2, 3]);
        let imm = nan_bits(&mut g.r, wide);
        let t = if wide { F64 } else { F32 };
        let mut c = vec![0];
        let save = std::mem::take(&mut g.c);
        match form {
            0 => g.c.extend_from_slice(&[0x20, 0, 0x20, 1]),
            2 => {
                g.fconst(wide, imm);
                g.c.extend_from_slice(&[0x20, 1]);
            }
            _ => {
                g.c.extend_from_slice(&[0x20, 0]);
                g.fconst(wide, imm);
            }
        }
        g.emit(k + if wide { 0xa0 } else { 0x92 });
        g.emit(0x0b);
        c.extend(std::mem::replace(&mut g.c, save));
        g.types.push((vec![t, t], vec![t]));
        g.nan_helper = Some((nf + specials.len() as u32, wide, k, form, imm));
        specials.push((g.types.len() as u32 - 1, None, c));
    }
    for s in &specials {
        g.funcs.push(s.0);
    }
    let lead = move |g: &mut Gen| {
        for (f, arg) in &calls {
            if let Some(n) = arg {
                g.i32c(*n);
            }
            g.emit(0x10);
            g.u(*f as u64);
            g.emit(0x1a);
        }
    };
    let mut codes = Vec::new();
    for f in 0..nf {
        let body = match f {
            0 => g.body(f, &|g: &mut Gen| {
                if g.types[g.funcs[0] as usize].1 == [I32] { g.expr(I32) }
            }),
            1 => g.body(f, &|g: &mut Gen| {
                if g.types[g.funcs[1] as usize].1 == [I32] {
                    if g.r.chance(9, 10) { g.i32c(4096) } else { g.expr(I32) }
                }
            }),
            3 => g.body(f, &|g: &mut Gen| {
                lead(g);
                if g.types[g.funcs[3] as usize].1 == [I64] {
                    if g.bits && g.types[g.funcs[3] as usize].0 == [I32, I32, I32] && g.r.chance(1, 8) {
                        g.nan_probe();
                    } else if g.r.chance(7, 10) {
                        g.i32c(1);
                        g.expr(I32);
                        g.emit(0x3a);
                        g.u(0);
                        g.u(0);
                        g.emit(0x42);
                        sleb(&mut g.c, 8589934592);
                    } else {
                        g.expr(I64)
                    }
                } else {
                    for t in g.types[g.funcs[3] as usize].1.clone() { g.expr(t) }
                }
            }),
            _ => g.body(f, &|g: &mut Gen| {
                for t in g.types[g.funcs[g.cur as usize] as usize].1.clone() {
                    g.expr(t)
                }
            }),
        };
        codes.push(body);
    }

    let mut m = b"\0asm\x01\0\0\0".to_vec();
    let mut s = Vec::new();
    uleb(&mut s, g.types.len() as u64);
    for (p, res) in &g.types {
        s.push(0x60);
        uleb(&mut s, p.len() as u64);
        s.extend_from_slice(p);
        uleb(&mut s, res.len() as u64);
        s.extend_from_slice(res);
    }
    section(&mut m, 1, &s);
    if g.r.chance(1, 100) {
        let mut s = vec![1];
        name(&mut s, "host");
        name(&mut s, "clock");
        s.push(0);
        s.push(0);
        section(&mut m, 2, &s);
    }
    let mut s = Vec::new();
    uleb(&mut s, g.funcs.len() as u64);
    for t in &g.funcs {
        uleb(&mut s, *t as u64);
    }
    section(&mut m, 3, &s);
    if !g.tables.is_empty() {
        let mut s = Vec::new();
        uleb(&mut s, g.tables.len() as u64);
        for (rt, min, max) in &g.tables {
            s.push(*rt);
            s.push(1);
            uleb(&mut s, *min as u64);
            uleb(&mut s, *max as u64);
        }
        section(&mut m, 4, &s);
    }
    let mut s = vec![1, 1];
    uleb(&mut s, g.pages as u64);
    uleb(&mut s, max_pages as u64);
    section(&mut m, 5, &s);
    if !g.globals.is_empty() {
        let mut s = Vec::new();
        uleb(&mut s, g.globals.len() as u64);
        for (t, mt) in g.globals.clone() {
            s.push(t);
            s.push(mt as u8);
            g.c.clear();
            if t == FUNCREF {
                if !g.declared.is_empty() && g.r.chance(1, 2) {
                    let f = g.r.pick(&g.declared.clone());
                    g.c.push(0xd2);
                    uleb(&mut g.c, f as u64);
                } else {
                    g.c.extend_from_slice(&[0xd0, FUNCREF]);
                }
            } else {
                g.konst(t);
            }
            s.extend_from_slice(&g.c);
            s.push(0x0b);
        }
        section(&mut m, 6, &s);
    }
    let mut exports = vec![("memory", 2u8, 0u32), ("open", 0, 0), ("alloc", 0, 1), ("free", 0, 2), ("answer", 0, 3)];
    if g.r.chance(1, 80) {
        let i = g.r.below(5) as usize;
        exports.remove(i);
    }
    let mut s = Vec::new();
    uleb(&mut s, exports.len() as u64);
    for (n, k, i) in exports {
        name(&mut s, n);
        s.push(k);
        uleb(&mut s, i as u64);
    }
    section(&mut m, 7, &s);
    if g.r.chance(1, 200) {
        section(&mut m, 8, &[4]);
    }
    if !elems.is_empty() {
        let mut s = Vec::new();
        uleb(&mut s, elems.len() as u64);
        for (mode, off, fs) in &elems {
            match mode {
                0 => {
                    s.push(0);
                    s.push(0x41);
                    sleb(&mut s, *off as i64);
                    s.push(0x0b);
                }
                1 => s.extend_from_slice(&[1, 0]),
                _ => s.extend_from_slice(&[3, 0]),
            }
            uleb(&mut s, fs.len() as u64);
            for f in fs {
                uleb(&mut s, *f as u64);
            }
        }
        section(&mut m, 9, &s);
    }
    if g.r.chance(19, 20) {
        let mut s = Vec::new();
        uleb(&mut s, datas.len() as u64);
        section(&mut m, 12, &s);
    }
    for (_, _, c) in &specials {
        let mut e = Vec::new();
        uleb(&mut e, c.len() as u64);
        e.extend_from_slice(c);
        codes.push(e);
    }
    let mut s = Vec::new();
    uleb(&mut s, codes.len() as u64);
    for c in &codes {
        s.extend_from_slice(c);
    }
    section(&mut m, 10, &s);
    let mut s = Vec::new();
    uleb(&mut s, datas.len() as u64);
    for (active, off, bytes) in &datas {
        if *active {
            s.push(0);
            s.push(0x41);
            sleb(&mut s, *off as i64);
            s.push(0x0b);
        } else {
            s.push(1);
        }
        uleb(&mut s, bytes.len() as u64);
        s.extend_from_slice(bytes);
    }
    section(&mut m, 11, &s);
    m
}

fn mutate(r: &mut Rng, m: &mut Vec<u8>) {
    for _ in 0..1 + r.below(3) {
        if m.is_empty() {
            return;
        }
        let at = r.below(m.len() as u64) as usize;
        match r.below(6) {
            0 => m[at] ^= 1 << r.below(8),
            1 => m[at] = r.next() as u8,
            2 => {
                m.remove(at);
            }
            3 => m.insert(at, r.next() as u8),
            4 => m.truncate(at),
            _ => m[at] = r.pick(&[0x00, 0x0b, 0x7f, 0x80, 0xff, 0x41, 0x20, 0xfc]),
        }
    }
}
