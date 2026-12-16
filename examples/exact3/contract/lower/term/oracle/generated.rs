// One seed per run. The panic hook prints the state at the start of
// the first failing case, including instructions and projected UTF-8.
use super::{Check, Plan, plan_warnings, projection, site, words};
use exact_plan::{
    Opcode, Stdlib,
    SlotsId, TypesId,
    asm::{Arg, Asm},
    builder::PlanBuilder,
    generated::{Operand, TypeKind},
};
use std::cell::RefCell;
mod k {
    include!(concat!(env!("K_ABI"), "/term.rs"));
}

thread_local! {
    static CURRENT: RefCell<(usize,u64,Vec<u8>,Vec<u8>)> = RefCell::default();
}

struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn count(&mut self) -> u32 {
        let r = self.next();
        [
            0,
            1,
            2,
            3,
            4,
            63,
            64,
            255,
            256,
            65536,
            0x7fff_ffff,
            0x8000_0000,
            u32::MAX,
            r as u32,
            r as u32,
            r as u32,
        ][(r >> 60) as usize]
    }
    fn number(&mut self) -> f64 {
        let r = self.next();
        let x = f64::from_bits(r);
        let values = [
            0.,
            -0.,
            -1.,
            1.,
            2.,
            -0.5,
            0.5,
            1.5,
            3.,
            7.,
            65535.,
            65536.,
            65537.,
            1e25,
            4503599627370495.5,
            9007199254740992.,
            f64::MAX,
            f64::MIN_POSITIVE,
            f64::from_bits(1),
            if x.is_finite() { x } else { 0. },
        ];
        values[(r % values.len() as u64) as usize]
    }
    fn text(&mut self) -> String {
        let mut text = String::new();
        for _ in 0..self.next() % 10 {
            let r = self.next();
            text.push(match r % 8 {
                0 => '\0',
                1 => '\n',
                2 => '\r',
                3 => '🦀',
                4 => 'é',
                5 => '中',
                _ => char::from_u32((r % 0x110000) as u32).unwrap_or('x'),
            });
        }
        text
    }

    // Raw opcodes with arbitrary operands are mostly refused by the
    // builder. Draw again until the Plan is admitted, as Check requires.
    fn plan(&mut self) -> Plan {
        loop {
            if let Some(plan) = self.attempt() {
                return plan;
            }
        }
    }

    fn raw(&mut self, a: &mut Asm, s: exact_plan::StrId) {
        let op = Opcode::ALL[(self.next() % Opcode::ALL.len() as u64) as usize];
        let mut args = Vec::new();
        for operand in op.operands() {
            let r = self.next();
            args.push(match operand {
                Operand::U8 => Arg::U8((r % 4) as u8),
                Operand::U16 => Arg::U16((r % 4) as u16),
                Operand::U32 => Arg::U32(self.count()),
                Operand::F64 => Arg::F64(self.number()),
                Operand::Str => Arg::Str(s),
                Operand::Enum(_) => Arg::Enum((r % 72) as u8),
                Operand::Idx(_) => Arg::Idx((r % 10) as u32),
            });
        }
        a.op(op, &args);
    }

    // A literal, or a typed slot when the plan declares slots.
    fn arg(&mut self, a: &mut Asm, s: exact_plan::StrId, empty: exact_plan::StrId, slots: u32) {
        match self.next() % 4 {
            0 => {
                a.number(self.number());
            }
            1 => {
                a.str(if self.next() & 1 == 0 { s } else { empty });
            }
            2 if slots > 0 => {
                a.load_slot(SlotsId((self.next() % slots as u64) as u32));
            }
            _ => {
                a.number(self.number()).call(Stdlib::Range);
            }
        }
    }

    fn call(&mut self, a: &mut Asm, s: exact_plan::StrId, empty: exact_plan::StrId, slots: u32) {
        for _ in 0..1 + self.next() % 3 {
            self.arg(a, s, empty, slots);
        }
        a.call(Stdlib::ALL[(self.next() % Stdlib::ALL.len() as u64) as usize]);
    }

    fn attempt(&mut self) -> Option<Plan> {
        let mut builder = PlanBuilder::new(0, 1);
        let mut a = Asm::new();
        let text = self.text();
        let s = builder.str(&text);
        let empty = builder.str("");
        // Half of the plans declare types, list maxima, a record, an option
        // and slots, so typed reads, fields and record joins are reached.
        let typed = self.next() & 1 == 0;
        let mut types: Vec<TypesId> = Vec::new();
        let mut slots = 0u32;
        if typed {
            let number = builder.primitive(TypeKind::Number);
            let string = builder.primitive(TypeKind::String);
            let numbers = builder.list(number);
            let cap = if self.next() & 1 == 0 {
                None
            } else {
                std::num::NonZeroU32::new(self.count())
            };
            let strings = builder.list_with_maximum(string, cap);
            let record = builder.record("R", &[("n", number), ("xs", numbers), ("t", strings)]);
            // Without any maximum the plan has no list maxima table at all.
            let most = (self.next() % 600) as u32;
            let records = builder.list_with_maximum(record, std::num::NonZeroU32::new(most.saturating_sub(300)));
            let option = builder.option(numbers);
            types = vec![number, string, numbers, strings, record, records, option];
            for (name, ty) in [("a", numbers), ("b", strings), ("c", records), ("d", number)] {
                let mut init = Asm::new();
                if ty == number {
                    init.number(self.number());
                } else {
                    init.list(0);
                }
                let code = builder.code(init);
                builder.slot(name, ty, code);
                slots += 1;
            }
        }
        let ops = [
            Opcode::Sub,
            Opcode::Mul,
            Opcode::Div,
            Opcode::Add,
            Opcode::Rem,
        ];
        let calls = [
            Stdlib::Range,
            Stdlib::Ceil,
            Stdlib::Round,
            Stdlib::Floor,
            Stdlib::Max,
            Stdlib::Min,
            Stdlib::Join,
            Stdlib::Split,
        ];
        for _ in 0..1 + self.next() % 10 {
            match self.next() % 46 {
                0..=3 => {
                    a.number(self.number());
                }
                4 => {
                    a.list(self.count());
                }
                5 => {
                    a.native_props(self.count());
                }
                6 => {
                    a.number(self.number())
                        .number(self.number())
                        .native_props(1);
                }
                7 => {
                    a.str(s).str(empty).call(Stdlib::Split);
                }
                8 => {
                    a.str(s)
                        .str(s)
                        .call(Stdlib::Split)
                        .str(empty)
                        .call(Stdlib::Join);
                }
                9..=10 => {
                    a.number(self.number()).call(Stdlib::Range);
                }
                11 => {
                    a.call(calls[(self.next() % 8) as usize]);
                }
                // Any library function over up to three literal arguments.
                12 => {
                    for _ in 0..self.next() % 4 {
                        if self.next() & 1 == 0 {
                            a.number(self.number());
                        } else {
                            a.str(if self.next() & 1 == 0 { s } else { empty });
                        }
                    }
                    a.call(Stdlib::ALL[(self.next() % Stdlib::ALL.len() as u64) as usize]);
                }
                13..=15 => {
                    a.number(self.number())
                        .number(self.number())
                        .simple(ops[(self.next() % 5) as usize])
                        .call(Stdlib::Range);
                }
                16 => {
                    a.number(self.number())
                        .call(calls[1 + (self.next() % 3) as usize])
                        .call(Stdlib::Range);
                }
                17 => {
                    a.number(self.number())
                        .number(self.number())
                        .call(calls[4 + (self.next() % 2) as usize])
                        .call(Stdlib::Range);
                }
                18..=21 => {
                    let end = a.label();
                    if self.next() & 1 == 1 {
                        a.number(2.).list(1);
                    }
                    let op = if self.next() & 1 == 0 {
                        Opcode::Map
                    } else {
                        Opcode::Filter
                    };
                    a.each_item(op, end);
                    if self.next() & 1 == 0 {
                        let inner = a.label();
                        a.list(0)
                            .each_item(op, inner)
                            .number(self.number())
                            .place(inner);
                    }
                    // An empty callback body leaves no item value.
                    if self.next() % 4 != 0 {
                        a.number(self.number());
                    }
                    a.place(end);
                }
                22 => {
                    let other = a.label();
                    let end = a.label();
                    a.bool(true)
                        .jump_if_false(other)
                        .number(self.number())
                        .jump(end)
                        .place(other)
                        .number(self.number())
                        .place(end);
                }
                23 => {
                    a.simple(Opcode::Pop);
                }
                24 => {
                    a.number(self.number())
                        .bind_local()
                        .load_local(0)
                        .drop_local();
                }
                25 => {
                    a.load_local(self.next() as u16);
                }
                26 => {
                    a.load_item(self.next() as u16);
                }
                27 => {
                    a.str(s);
                }
                31..=34 if typed => {
                    a.load_slot(SlotsId((self.next() % slots as u64) as u32));
                    match self.next() % 4 {
                        0 => {
                            a.call(Stdlib::Length).call(Stdlib::Range);
                        }
                        1 => {
                            let end = a.label();
                            a.each_item(Opcode::Map, end).load_local(0).place(end);
                        }
                        2 => {
                            a.simple(Opcode::Unwrap);
                        }
                        _ => {}
                    }
                }
                35..=36 if typed => {
                    a.number(self.number())
                        .list(self.next() as u32 % 3)
                        .str(s)
                        .list(1)
                        .record(types[4]);
                    if self.next() & 1 == 0 {
                        a.field((self.next() % 4) as u16);
                    }
                }
                37 if typed => {
                    a.load_slot(SlotsId(2));
                    let end = a.label();
                    a.each_item(Opcode::Map, end)
                        .load_local(0)
                        .field((self.next() % 3) as u16)
                        .place(end);
                }
                // A library call over the result of another, so each
                // call's result form reaches the next call's argument.
                38..=39 => {
                    self.call(&mut a, s, empty, slots);
                    for _ in 0..self.next() % 2 {
                        self.arg(&mut a, s, empty, slots);
                    }
                    a.call(Stdlib::ALL[(self.next() % Stdlib::ALL.len() as u64) as usize]);
                }
                // Two calls joined at a branch, then used by a third.
                40..=41 => {
                    let other = a.label();
                    let end = a.label();
                    a.bool(self.next() & 1 == 0).jump_if_false(other);
                    self.call(&mut a, s, empty, slots);
                    a.jump(end).place(other);
                    self.call(&mut a, s, empty, slots);
                    a.place(end);
                    if self.next() & 1 == 0 {
                        a.call(Stdlib::ALL[(self.next() % Stdlib::ALL.len() as u64) as usize]);
                    }
                }
                // Parameters of a typed action, read in or past range,
                // then measured, iterated, projected or stored.
                42..=43 if typed => {
                    a.load_param((self.next() % 4) as u16);
                    match self.next() % 5 {
                        0 => {
                            a.call(Stdlib::Length).call(Stdlib::Range);
                        }
                        1 => {
                            let end = a.label();
                            a.each_item(Opcode::Map, end).load_local(0).place(end);
                        }
                        2 => {
                            a.field((self.next() % 3) as u16);
                        }
                        3 => {
                            a.store_slot(SlotsId((self.next() % slots as u64) as u32));
                        }
                        _ => {}
                    }
                }
                _ => self.raw(&mut a, s),
            }
        }
        let code = builder.code(a);
        // A typed action takes parameters and declares writes; a second
        // action's parameters follow its rows in the params table.
        let mut params: Vec<(&str, TypesId)> = Vec::new();
        let mut writes = Vec::new();
        if typed {
            for name in ["p0", "p1", "p2"].iter().take((self.next() % 4) as usize) {
                params.push((name, types[(self.next() % types.len() as u64) as usize]));
            }
            for slot in 0..slots {
                if self.next() & 1 == 0 {
                    writes.push(SlotsId(slot));
                }
            }
        }
        builder.action("act", &params, &writes, code);
        if typed && self.next() & 1 == 0 {
            let mut body = Asm::new();
            body.number(1.);
            let other = builder.code(body);
            let ty = types[(self.next() % types.len() as u64) as usize];
            builder.action("other", &[("q", ty), ("r", types[4])], &[], other);
        }
        builder.finish().ok()
    }
}

fn compare_sites(m: &[u64], check: &Check<'_>, tracked: bool) {
    let mut at = k::cl_termination_check_bounds(m).unwrap() as usize;
    assert_eq!(m[33] as usize, check.bounds().len());
    if tracked {
        assert_eq!(
            k::cl_termination_check_iteration_sites(m).unwrap() as usize,
            check.iteration_sites()
        );
        assert_eq!(
            k::cl_termination_check_has_warnings(m).unwrap(),
            check.has_warnings()
        );
        let c = k::cl_termination_check_coverage(m).unwrap();
        for (i, (_, visited, expected)) in check.coverage().rows().enumerate() {
            assert_eq!(m[c.visited as usize + i], visited as u64);
            assert_eq!(m[c.expected as usize + i], expected as u64);
        }
    }
    for row in check.bounds() {
        assert_ne!(at, 0);
        assert_eq!(&m[at + 1..at + 4], site(row.site).map(u64::from));
        for (j, bound) in [&row.steps, &row.instances].into_iter().enumerate() {
            let q = m[at + 4 + j] as usize;
            let root = m[q + 6] as usize;
            let mut want = Vec::new();
            words(bound, &mut want);
            if root == 0 {
                assert_eq!(want, [0, m[q + 5]]);
            } else if m[root] == 0 {
                assert_eq!(want, [1, m[root + 2]]);
            } else {
                let start = m[root + 4] as usize;
                assert_eq!(&want[..2], &[2, m[root + 5]]);
                assert_eq!(&want[2..], &m[start..start + m[root + 5] as usize]);
            }
        }
        at = m[at] as usize;
    }
    assert_eq!(at, 0);
    compare_emit(m, b, warnings);
}

// The flattened delivery through the shared cl_emit_warnings agrees with
// Rust and with the list it reads: one root span row, so every origin is 0.
fn compare_emit(m: &[u64], b: &[u8], warnings: &[contract_lower::LowerError]) {
    let n = warnings.len();
    let (mut sites, mut words, mut text) = (vec![0; 1 + 4 * n], vec![0; 9 * n], vec![0; b.len() + 64 * n]);
    assert_eq!(
        k::cl_termination_emit(m, b, &[0; 6], &mut sites, &mut words, &mut text).unwrap(),
        0
    );
    assert_eq!(sites[0] as usize, n);
    let mut at = m[53] as usize;
    for (i, w) in warnings.iter().enumerate() {
        let (s, d) = (&sites[1 + 4 * i..5 + 4 * i], &words[9 * i..9 * i + 9]);
        let r = m[at + 1] as usize;
        let handler = if m[r + 1] == 3 { m[r + 3] } else { 0 };
        assert_eq!(s[..3].iter().map(|&x| x as u64).collect::<Vec<_>>(), [m[r + 1], m[r + 2], handler]);
        assert_eq!(w.id.as_bytes(), &text[d[0] as usize..d[1] as usize]);
        assert_eq!(w.message.as_bytes(), &text[d[2] as usize..d[3] as usize]);
        assert_eq!((s[3], &d[4..]), (0, &[0u32; 5][..]));
        at = m[at] as usize;
    }
}

fn compare_messages(m: &[u64], b: &[u8], warnings: &[contract_lower::LowerError]) {
    let mut at = m[53] as usize;
    assert_eq!(warnings.len(), m[55] as usize);
    for w in warnings {
        assert_ne!(at, 0);
        let mut id = [0u8; 64];
        let n = k::cl_termination_warning_id(u32::try_from(m[at + 2]).unwrap(), &mut id).unwrap();
        assert_eq!(w.id.as_bytes(), &id[..n as usize]);
        let r = m[at + 4];
        let start = (r >> 32) as usize;
        assert_eq!(w.message.as_bytes(), &b[start..start + r as u32 as usize]);
        assert_eq!(m[at + 3], 0);
        assert_eq!(
            (w.span.line, w.span.col, w.span.end_col, w.span.source_id),
            (0, 0, 0, 0)
        );
        at = m[at] as usize;
    }
    assert_eq!(at, 0);
    compare_emit(m, b, warnings);
}

// The flattened delivery through the shared cl_emit_warnings agrees with
// Rust and with the list it reads: one root span row, so every origin is 0.
fn compare_emit(m: &[u64], b: &[u8], warnings: &[contract_lower::LowerError]) {
    let n = warnings.len();
    let (mut sites, mut words, mut text) = (vec![0; 1 + 4 * n], vec![0; 9 * n], vec![0; b.len() + 64 * n]);
    assert_eq!(
        k::cl_termination_emit(m, b, &[0; 6], &mut sites, &mut words, &mut text).unwrap(),
        0
    );
    assert_eq!(sites[0] as usize, n);
    let mut at = m[53] as usize;
    for (i, w) in warnings.iter().enumerate() {
        let (s, d) = (&sites[1 + 4 * i..5 + 4 * i], &words[9 * i..9 * i + 9]);
        let r = m[at + 1] as usize;
        let handler = if m[r + 1] == 3 { m[r + 3] } else { 0 };
        assert_eq!(s[..3].iter().map(|&x| x as u64).collect::<Vec<_>>(), [m[r + 1], m[r + 2], handler]);
        assert_eq!(w.id.as_bytes(), &text[d[0] as usize..d[1] as usize]);
        assert_eq!(w.message.as_bytes(), &text[d[2] as usize..d[3] as usize]);
        assert_eq!((s[3], &d[4..]), (0, &[0u32; 5][..]));
        at = m[at] as usize;
    }
}

// The first plans of the same sequence, recorded with Rust's answers in
// the format of plans.txt, so the K-only mutation check replays them.
pub fn sample(n: usize) {
    let mut rng = Random(0x9e3779b97f4a7c15);
    for i in 0..n {
        let plan = rng.plan();
        super::record(&format!("gen{i}"), &plan, None, true);
        for _ in 0..5 {
            rng.next();
        }
    }
}

// Generated plans that refused a mutant the fixed cases accepted. They are
// recorded by index into the same seeded sequence.
pub fn picks(indices: &[usize]) {
    let mut rng = Random(0x9e3779b97f4a7c15);
    let last = indices.iter().max().copied().unwrap_or(0);
    for i in 0..=last {
        let plan = rng.plan();
        if indices.contains(&i) {
            super::record(&format!("pick{i}"), &plan, None, true);
        }
        for _ in 0..5 {
            rng.next();
        }
    }
}

pub fn run() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        CURRENT.with(|cell| {
            let v = cell.borrow();
            eprintln!(
                "case {} state {:#x} code {:02x?} text {:02x?}",
                v.0, v.1, v.2, v.3
            );
        });
        previous(info);
    }));
    let mut rng = Random(0x9e3779b97f4a7c15);
    let mut m = vec![0; 8192];
    let mut b = vec![0; 4096];
    let mut checked = 0;
    let mut invalid = 0;
    for i in 0..1_000_000 {
        CURRENT.with(|cell| *cell.borrow_mut() = (i, rng.0, vec![], vec![]));
        let plan = rng.plan();
        let (p, text) = projection::project(&plan);
        let code = &*plan.code;
        CURRENT.with(|cell| {
            let mut v = cell.borrow_mut();
            v.2.extend(code);
            v.3.extend(&text);
        });
        let check = Check::new(&plan);
        let warnings = plan_warnings(&plan);
        assert_eq!(
            k::cl_termination_check_new(&mut m, &p, &text, code).unwrap(),
            0
        );
        compare_sites(&m, &check, true);
        assert_eq!(
            k::cl_termination_check_warnings(&mut m, &mut b, &p, &text, &[], false, 0).unwrap(),
            0
        );
        compare_messages(&m, &b, &warnings);
        // These generated actions have no render bindings or source map.
        assert_eq!(
            k::cl_termination_check_with_render_bindings(&mut m, &p, &text, code, false).unwrap(),
            0
        );
        compare_sites(&m, &check, true);
        assert_eq!(
            k::cl_termination_bounds(&mut m, &p, &text, code).unwrap(),
            0
        );
        compare_sites(&m, &check, false);
        assert_eq!(
            k::cl_termination_plan_warnings(&mut m, &mut b, &p, &text, code).unwrap(),
            0
        );
        compare_messages(&m, &b, &warnings);
        assert_eq!(
            k::cl_termination_plan_warnings_mapped(&mut m, &mut b, &p, &text, code, &[]).unwrap(),
            0
        );
        compare_messages(&m, &b, &warnings);
        assert_eq!(
            k::cl_termination_append_warnings(&mut m, &mut b, &p, &text, code, &[], true).unwrap(),
            0
        );
        compare_messages(&m, &b, &warnings);

        let mut raw = [0u8; 32];
        for word in raw.chunks_exact_mut(8) {
            word.copy_from_slice(&rng.next().to_le_bytes());
        }
        let n = (rng.next() % 33) as usize;
        let bytes = &raw[..n];
        let valid = std::str::from_utf8(bytes).is_ok();
        assert_eq!(
            k::plan_utf8(bytes, 0, projection::width(n)).unwrap(),
            valid,
            "{bytes:02x?}"
        );
        if !valid {
            invalid += 1;
        }
        checked += 1;
    }
    println!("{checked} plans, {checked} byte strings, {invalid} invalid");
}
