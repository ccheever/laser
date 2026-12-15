use alloc::{vec, vec::Vec};
use exact_plan::{
    ActionsId, BindingsRow, Code, ModulesRow, NodesRow, Opcode, Plan, SlotsId, Stdlib, StrId,
    Value as V,
};
pub(crate) mod k {
    include!(concat!(env!("OUT_DIR"), "/bytecode.rs"));
}
mod tables;
pub(crate) use tables::Tables;
pub(crate) struct Instruction {
    pub op: Opcode,
    pub operand: u64,
    pub second: u64,
    pub third: u64,
    pub string: Option<StrId>,
    pub function: Option<Stdlib>,
}
#[derive(Default)]
pub(crate) struct Scan {
    #[cfg(test)]
    pub instructions: usize,
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum Value {
    Bool(bool),
    Number(f64),
    Str(StrId),
}
#[derive(Debug)]
pub(crate) enum ExpressionError {
    Opcode(Opcode),
    Shape,
}
pub enum ClipboardSite<'a> {
    Module(&'a ModulesRow),
    Command(&'a str),
}

impl Scan {
    pub fn walk(&mut self, bytes: &[u8], mut f: impl FnMut(Instruction)) {
        let mut dst = [0; 98];
        let mut pc = 0;
        loop {
            let status = k::cp_scan_walk(bytes, pc, &mut dst).unwrap();
            assert!(status <= 1);
            for s in dst[2..].chunks_exact(6).take(dst[1] as usize) {
                #[cfg(test)]
                {
                    self.instructions += 1;
                }
                f(Instruction {
                    op: Opcode::from_wire(s[0] as u8).unwrap(),
                    operand: s[1],
                    second: s[2],
                    third: s[3],
                    string: (s[4] != u32::MAX as u64).then_some(StrId(s[4] as u32)),
                    function: (s[5] != u32::MAX as u64)
                        .then(|| Stdlib::from_wire(s[5] as u8).unwrap()),
                });
            }
            if status == 0 {
                break;
            }
            pc = dst[0] as u32;
        }
    }
    pub fn literal(&mut self, bytes: &[u8]) -> Result<Value, ExpressionError> {
        let mut dst = [0; 3];
        let status = k::cp_literal(bytes, &mut dst).unwrap();
        #[cfg(test)]
        {
            self.instructions += dst[0] as usize;
        }
        match status {
            0 => Ok(match dst[1] {
                0 => Value::Bool(dst[2] != 0),
                1 => Value::Number(f64::from_bits(dst[2])),
                2 => Value::Str(StrId(dst[2] as u32)),
                _ => unreachable!(),
            }),
            1 => Err(ExpressionError::Shape),
            2 => Err(ExpressionError::Opcode(
                Opcode::from_wire(dst[1] as u8).unwrap(),
            )),
            _ => panic!("invalid instruction"),
        }
    }
}
pub(crate) fn valid_guard_flow(code: &[u8]) -> bool {
    k::cp_valid_guard_flow(code, &mut vec![0; code.len() * 2 + 1]).unwrap()
}
pub(crate) fn guard_call(b: &BindingsRow, op: Opcode, function: u64) -> bool {
    k::cp_guard_call(b.kind as u32, b.id as u32, op as u32, function).unwrap()
}

pub(crate) struct Reply(pub bool, pub Vec<u64>);
impl Tables {
    pub(crate) fn run(&self, p: &Plan, op: u32, flags: u32, arg: u32) -> Reply {
        let mut w = vec![0; self.p.len() + p.code.len()];
        self.invoke(&p.code, op, flags, arg, &mut w)
    }
    // Bound both loans by the physical spans that may be visited. Shared
    // spans count once per reference, including repeated argument ranges.
    // No instruction decoding or dependency decisions happen here.
    fn loan_limit(&self, code: &[u8], op: u32) -> usize {
        let p = &self.p;
        let rows = |a: usize| &p[p[a] as usize..p[a + 1] as usize];
        let mut words = p.len() as u64 + code.len() as u64;
        if (5..=7).contains(&op) {
            // Four words per vertex fit inside its five or nine columns.
            // A read edge costs two words and at least five input bytes.
            let mut span = |bytes: u32| words = words.saturating_add(u64::from(bytes / 5) * 2);
            for d in rows(1).chunks_exact(5) {
                span(d[1]);
            }
            for r in rows(8).chunks_exact(9) {
                for range in r[3..].chunks_exact(2) {
                    let at = range[0] as usize * 2;
                    let count = range[1] as usize * 2;
                    for a in rows(9)[at..at + count].chunks_exact(2) {
                        span(a[1]);
                    }
                }
            }
            for page in rows(10).chunks_exact(5) {
                span(page[2]);
                span(page[4]);
            }
        } else {
            for a in rows(6).chunks_exact(4) {
                words = words.saturating_add(u64::from(a[1] / 5));
            }
        }
        words.min(u32::MAX as u64) as usize
    }

    pub(crate) fn try_invoke(
        &self,
        code: &[u8],
        op: u32,
        flags: u32,
        arg: u32,
        w: &mut Vec<u32>,
    ) -> Result<Reply, &'static str> {
        let mut limit = None;
        loop {
            let n = w
                .len()
                .saturating_mul(2)
                .saturating_add(8)
                .min(u32::MAX as usize);
            let mut dst = Vec::new();
            dst.try_reserve_exact(n).map_err(|_| "result allocation")?;
            dst.resize(n, 0);
            let status = k::cp_bytecode(&self.p, &self.text, code, op, flags, arg, w, &mut dst)
                .map_err(|_| "K bytecode trap")?;
            if status == 3 {
                let cap = *limit.get_or_insert_with(|| self.loan_limit(code, op));
                let next = w.len().saturating_mul(2).min(cap);
                if next <= w.len() {
                    return Err("K bytecode capacity exhausted");
                }
                w.try_reserve_exact(next - w.len())
                    .map_err(|_| "scratch allocation")?;
                w.resize(next, 0);
                continue;
            }
            if status > 1 || dst[0] >= dst.len() as u64 {
                return Err("invalid K bytecode reply");
            }
            dst.truncate(1 + dst[0] as usize);
            dst.remove(0);
            return Ok(Reply(status == 0, dst));
        }
    }
    fn invoke(&self, code: &[u8], op: u32, flags: u32, arg: u32, w: &mut Vec<u32>) -> Reply {
        // The original API has no error channel for a broken ABI contract.
        self.try_invoke(code, op, flags, arg, w)
            .expect("admitted plan and valid bytecode loans")
    }
}
pub(crate) fn call(p: &Plan, op: u32) -> Reply {
    Tables::new(p).run(p, op, 0, 0)
}
fn bind(p: &Plan, b: &BindingsRow, op: u32, flags: u32, arg: u32) -> Reply {
    let mut t = Tables::new(p);
    t.binding(b);
    t.run(p, op, flags, arg)
}
fn value(p: &Plan, s: &[u64]) -> V {
    match s[0] {
        0 => V::Bool(s[1] != 0),
        1 => V::Number(f64::from_bits(s[1])),
        2 => V::str(p.str(StrId(s[1] as u32))),
        3 => V::Option(None),
        _ => unreachable!(),
    }
}
impl Reply {
    fn visit(&self, p: &Plan, mut add: impl FnMut(V) -> Option<()>) -> Option<()> {
        for s in self.1.chunks_exact(2) {
            add(value(p, s))?;
        }
        self.0.then_some(())
    }
    fn words(&self, p: &Plan, mut valid: impl FnMut(&str) -> bool) -> bool {
        self.1.iter().all(|i| valid(p.str(StrId(*i as u32)))) && self.0
    }
}
pub fn native_action_entries(p: &Plan) -> impl Iterator<Item = ActionsId> + '_ {
    call(p, 0).1.into_iter().map(|i| ActionsId(i as u32))
}
pub fn clipboard_module(p: &Plan, m: &ModulesRow) -> bool {
    let mut t = Tables::new(p);
    t.module(m);
    t.run(p, 1, 0, 0).0
}
pub fn clipboard_command(p: &Plan, s: &str) -> bool {
    let mut t = Tables::new(p);
    t.name(s);
    t.run(p, 2, 0, 0).0
}
pub fn clipboard_writer_required(p: &Plan) -> bool {
    call(p, 3).0
}
pub fn admit_clipboard<const PACKAGES: bool>(
    p: &Plan,
    site: ClipboardSite<'_>,
    linked: bool,
    required: &mut Option<bool>,
) -> bool {
    let mut t = Tables::new(p);
    let mut flags = PACKAGES as u32 + 2 * linked as u32;
    match site {
        ClipboardSite::Module(m) => t.module(m),
        ClipboardSite::Command(s) => {
            flags += 4;
            t.name(s)
        }
    }
    let r = t.run(p, 4, flags, required.map_or(0, |v| 1 + v as u32));
    *required = match r.1[0] {
        0 => None,
        1 => Some(false),
        2 => Some(true),
        _ => unreachable!(),
    };
    r.0
}
fn indices(s: &[u64]) -> Vec<usize> {
    s.iter().map(|&x| x as usize).collect()
}
pub(super) fn derive_order<const DATA: bool, const SELECT: u32>(
    p: &Plan,
    track: bool,
) -> Result<(Vec<usize>, Vec<usize>), &'static str> {
    let r = Tables::new(p).run(
        p,
        5,
        (SELECT & crate::PAGINATED) | DATA as u32 | ((track as u32) << 1),
        0,
    );
    if !r.0 {
        return Err("derives.cycle");
    }
    let split = r.1.len() - r.1[0] as usize;
    Ok((indices(&r.1[split..]), indices(&r.1[1..split])))
}
fn order(p: &Plan, op: u32) -> Result<Vec<usize>, &'static str> {
    let r = call(p, op);
    r.0.then(|| indices(&r.1)).ok_or("derives.cycle")
}
pub fn derive_evaluation_order(p: &Plan) -> Result<Vec<usize>, &'static str> {
    order(p, 6)
}
pub fn resource_evaluation_order(p: &Plan) -> Result<Vec<usize>, &'static str> {
    order(p, 7)
}
pub fn optional_displays(p: &Plan) -> u32 {
    call(p, 8).1[0] as u32
}
pub fn display_toggles(p: &Plan) -> u32 {
    call(p, 9).1[0] as u32
}
pub fn binding_literal_value(p: &Plan, b: &BindingsRow) -> Option<V> {
    let r = bind(p, b, 10, 0, 0);
    r.0.then(|| value(p, &r.1))
}
pub fn binding_closed_values(
    p: &Plan,
    b: &BindingsRow,
    add: impl FnMut(V) -> Option<()>,
) -> Option<()> {
    bind(p, b, 11, 0, 0).visit(p, add)
}
pub(crate) fn binding_values<const SELECT: u32>(
    p: &Plan,
    b: &BindingsRow,
    identical: bool,
    strict: bool,
    add: impl FnMut(V) -> Option<()>,
) -> Option<()> {
    bind(p, b, 12, SELECT, identical as u32 + 2 * strict as u32).visit(p, add)
}
pub fn closed_values(p: &Plan, b: &BindingsRow, add: impl FnMut(V) -> Option<()>) -> Option<()> {
    binding_values::<0>(p, b, false, false, add)
}
pub(crate) fn guarded_values<const SELECT: u32>(
    p: &Plan,
    b: &BindingsRow,
    add: impl FnMut(V) -> Option<()>,
) -> Option<()> {
    binding_values::<SELECT>(p, b, false, false, add)
}
pub fn literal_numbers(p: &Plan, b: &BindingsRow) -> Option<Vec<f64>> {
    let r = bind(p, b, 13, 0, 0);
    r.0.then(|| r.1.into_iter().map(f64::from_bits).collect())
}
pub(crate) fn word_domain<const REJECT_NUMBERS: bool>(
    p: &Plan,
    b: &BindingsRow,
    valid: impl FnMut(&str) -> bool,
) -> bool {
    bind(p, b, 14, 0, REJECT_NUMBERS as u32).words(p, valid)
}
pub fn closed_words(p: &Plan, b: &BindingsRow, mut word: impl FnMut(&str)) -> bool {
    word_domain::<false>(p, b, |s| {
        word(s);
        true
    })
}
pub fn closed_string_words(p: &Plan, b: &BindingsRow, mut word: impl FnMut(&str)) -> bool {
    bind(p, b, 14, 0, 2).words(p, |s| {
        word(s);
        true
    })
}
pub fn active_press_cue(p: &Plan, b: &BindingsRow) -> bool {
    bind(p, b, 15, 0, 0).0
}
pub fn has_press_action(p: &Plan, n: &NodesRow) -> bool {
    let mut t = Tables::new(p);
    t.node(n);
    t.run(p, 16, 0, 0).0
}
pub(crate) fn local_display_guard<const OPTIONAL: bool>(p: &Plan, b: &BindingsRow) -> bool {
    bind(p, b, 17, 0, OPTIONAL as u32).0
}
pub(crate) fn value_expr(p: &Plan, b: &BindingsRow) -> Option<Code> {
    let r = bind(p, b, 18, 0, 0);
    r.0.then(|| Code {
        offset: r.1[0] as u32,
        len: r.1[1] as u32,
    })
}
pub(crate) fn offset_values(
    p: &Plan,
    b: &BindingsRow,
    terminal: bool,
    accept: impl Fn(&V) -> Option<()>,
) -> bool {
    bind(p, b, 19, 0, terminal as u32)
        .visit(p, |v| accept(&v))
        .is_some()
}
pub(crate) fn string_choice<'a>(p: &'a Plan, b: &BindingsRow) -> Option<[(u32, &'a str); 2]> {
    let r = bind(p, b, 20, 0, 0);
    r.0.then(|| [0, 2].map(|i| (r.1[i] as u32, p.str(StrId(r.1[i + 1] as u32)))))
}
pub(crate) fn external_slot(p: &Plan, slot: SlotsId) -> bool {
    Tables::new(p).run(p, 22, 0, slot.0).0
}

#[cfg(test)]
mod domain {
    use super::*;
    use alloc::collections::BTreeSet;
    type Value = V;
    // Repack the private decoded-step test fixture for the byte-oriented ABI.
    fn branch<const SELECT: u32>(
        p: &Plan,
        b: &BindingsRow,
        steps: &[(u64, Opcode, u64)],
        join: u64,
        values: &mut Vec<V>,
        seen: &mut BTreeSet<(u64, usize)>,
        depth: usize,
    ) -> Option<()> {
        let mut t = Tables::new(p);
        t.binding(b);
        let mut code = p.code.to_vec();
        t.p[42] = code.len() as u32;
        t.p[43] = join as u32 + 1;
        for &(at, op, arg) in steps {
            assert_eq!(code.len() - t.p[42] as usize, at as usize);
            code.push(op as u8);
            let mut n = 0;
            for o in op.operands() {
                n += match o {
                    exact_plan::Operand::U8 | exact_plan::Operand::Enum(_) => 1,
                    exact_plan::Operand::U16 => 2,
                    exact_plan::Operand::F64 => 8,
                    _ => 4,
                };
            }
            code.extend_from_slice(&arg.to_le_bytes()[..n]);
        }
        code.push(Opcode::Return as u8);
        let mut w = vec![0; t.p.len() + code.len()];
        for &(id, d) in seen.iter() {
            w[id as usize] |= 1 << d
        }
        let r = t.invoke(&code, 21, SELECT, depth as u32, &mut w);
        for (id, mask) in w.iter().take(p.derives.len()).enumerate() {
            for d in 0..32 {
                if mask & (1 << d) != 0 {
                    seen.insert((id as u64, d));
                }
            }
        }
        r.visit(p, |v| {
            values.push(v);
            Some(())
        })
    }
    // Insert the pinned unit test here.
}
