//! @ref LLP 0049.017.011#following-the-outer-call
//! Inspect nested procedures without selecting them. Keep relocations symbolic
//! until the whole graph is present. Reuse entry expansion and LLVM encoding.
use super::super::{
    Body, FLAGS, Plan, Result, Row, allowed, clobbers,
    decode::{Op, decode},
    encode_rows, names, row,
};
use super::number;
use crate::region::identifier;
use laser_ir::IrModule;
use std::{collections::BTreeMap, path::Path};

pub struct Edge {
    pub index: usize,
    pub target: String,
    pub link: bool,
}

pub struct Procedure {
    pub name: String,
    pub align: u32,
    pub words: Vec<u32>,
    pub edges: Vec<Edge>,
    declared: u128,
    written: u128,
}

// Closed stack operands only. Saving and restoring FP/LR are frame
// obligations in the proof, never extra scratch permissions.
fn stack(text: &str) -> Result<Option<(String, u128)>> {
    let Some((op, args)) = text.split_once(char::is_whitespace) else {
        return Ok(None);
    };
    let args = args.split(',').map(str::trim).collect::<Vec<_>>();
    let imm = |s: &str, suffix: &str, max, scale| {
        number(
            s.strip_suffix(suffix)
                .ok_or("missing stack operand suffix")?,
            "#",
            max,
            scale,
        )
    };
    let x = |s| number(s, "x", 17, 1);
    let (out, bits) = match (op, args.as_slice()) {
        ("mov", ["x29", "sp"]) => ("mov x29,sp".into(), 0),
        ("stp", ["x29", "x30", "[sp", off]) => {
            let n = number(
                off.strip_suffix("]!").ok_or("expected frame pre-index")?,
                "#-",
                512,
                16,
            )?;
            if n == 0 {
                return Err("empty frame".into());
            }
            (format!("stp x29,x30,[sp,#-{n}]!"), 0)
        }
        ("ldp", ["x29", "x30", "[sp]", off]) => {
            let n = imm(off, "", 496, 16)?;
            if n == 0 {
                return Err("empty frame".into());
            }
            (format!("ldp x29,x30,[sp],#{n}"), 0)
        }
        ("add", [d, "sp", off]) => {
            let d = x(d)?;
            let n = imm(off, "", 4095, 1)?;
            (format!("add x{d},sp,#{n}"), 1 << d)
        }
        ("ldr" | "str", [d, "[sp", off]) => {
            let size = if d.starts_with('w') { 4 } else { 8 };
            let prefix = if size == 4 { "w" } else { "x" };
            let reg = number(d, prefix, 17, 1)?;
            let n = imm(off, "]", 4095 * size, size)?;
            (
                format!("{op} {prefix}{reg},[sp,#{n}]"),
                if op == "ldr" { 1 << reg } else { 0 },
            )
        }
        _ => return Ok(None),
    };
    Ok(Some((out, bits)))
}

// Local reachability is independent of the interprocedural edges. A BL
// resumes locally, a tail call has no successor. A local loop may have
// back edges. Termination belongs to the behavioral proof.
fn reached(words: &[u32], edges: &[Edge], effects: &[Option<u128>]) -> Result<u128> {
    let mut pending = vec![0usize];
    let mut seen = vec![false; words.len()];
    let mut written = 0;
    while let Some(pc) = pending.pop() {
        let mark = seen.get_mut(pc).ok_or("caller falls outside its body")?;
        if *mark {
            continue;
        }
        *mark = true;
        if let Some(bits) = effects[pc] {
            written |= bits;
            if let Ok(i) = edges.binary_search_by_key(&pc, |e| e.index)
                && !edges[i].link
            {
                continue;
            }
        } else {
            let op = decode(pc, words[pc])?;
            written |= writes(op, words.len())?;
            match op {
                Op::Ret => continue,
                Op::Jump(to) => {
                    pending.push(to);
                    continue;
                }
                Op::Either(to, ..) => pending.push(to),
                _ => (),
            }
        }
        pending.push(pc + 1);
    }
    if let Some(i) = seen.iter().position(|&b| !b) {
        return Err(format!("unreachable caller word {i}"));
    }
    Ok(written)
}

fn writes(op: Op, len: usize) -> Result<u128> {
    let bit = |d: usize| {
        if allowed(d) {
            Ok(1u128 << d)
        } else {
            Err(format!("invalid scratch register {d}"))
        }
    };
    Ok(match op {
        Op::Ret | Op::Nop => 0,
        Op::Jump(to) | Op::Either(to, ..) if to < len => 0,
        Op::Jump(..) | Op::Either(..) | Op::Dispatch(..) => {
            return Err("expected local direct edge".into());
        }
        Op::Mask { dst: None, .. } => 1 << FLAGS,
        Op::Mask { dst: Some(d), .. }
        | Op::Umaddl(d, ..)
        | Op::Lanes(d, ..)
        | Op::Field(d, ..)
        | Op::Difference(d, ..)
        | Op::Mov(d, ..)
        | Op::Copy(d, ..)
        | Op::Adr(d, ..)
        | Op::Select(d, ..)
        | Op::Clz(d, ..)
        | Op::And(d, ..)
        | Op::Data(d, ..) => bit(d)?,
        Op::Ccmp(..) => 1 << FLAGS,
        Op::Arith { dst, flags, .. } => {
            let bits = if flags && dst == 31 { 0 } else { bit(dst)? };
            if flags { bits | (1 << FLAGS) } else { bits }
        }
        Op::Mem(m) => {
            let mut bits = if m.writeback { bit(m.base)? } else { 0 };
            if m.load {
                bits |= bit(m.a)?;
                if let Some(b) = m.b {
                    bits |= bit(b)?;
                }
            }
            bits
        }
    })
}

impl Procedure {
    pub fn parse(text: &str, m: &IrModule, providers: &[&str], stage: &Path) -> Result<Self> {
        let body = Body::parse_in(text, true, Some(m), 0, false)?;
        let name = body.name.to_owned();
        let align = body.align;
        let declared = clobbers(body.declared)?;
        if providers.contains(&name.as_str()) {
            let p = Plan::parse_in(text, Some(m))?;
            let words = p.obligations(m, stage, false)?.words;
            return Ok(Self {
                name,
                align,
                words,
                edges: vec![],
                declared,
                written: declared,
            });
        }
        if !body.choices.is_empty() || !body.placements.is_empty() {
            return Err("caller layout choices require a separate proof".into());
        }
        let mut rows = vec![];
        let mut effects = vec![];
        let mut edges = vec![];
        for (pc, r) in body.rows.iter().enumerate() {
            if !r.calls.is_empty() || r.direct.check(0, 0).is_err() {
                return Err(r.error("nested caller cannot discard an inline contract"));
            }
            let custom = |text: String| Row {
                line: r.line,
                text,
                targets: vec![],
                iteration: None,
                inline: vec![],
            };
            if let Some((op, target)) = r.text.split_once(char::is_whitespace)
                && matches!(op, "bl" | "b")
                && !body.labels.contains_key(target.trim())
            {
                let target = target.trim();
                if !identifier(target) {
                    return Err(r.error("expected procedure name"));
                }
                let link = op == "bl";
                edges.push(Edge {
                    index: pc,
                    target: target.into(),
                    link,
                });
                rows.push(custom(format!("{op} #0")));
                effects.push(Some(0));
            } else if let Some((ins, bits)) = stack(&r.text).map_err(|s| r.error(&s))? {
                rows.push(custom(ins));
                effects.push(Some(bits));
            } else {
                rows.push(row(&r.text, r.line, pc, &body.labels).map_err(|s| r.error(&s))?);
                effects.push(None);
            }
        }
        let lines = rows.iter().map(|r| (0, r)).collect::<Vec<_>>();
        let words = encode_rows(stage, &lines, |_, s| s)?;
        let written = reached(&words, &edges, &effects).map_err(|msg| format!("{name}: {msg}"))?;
        Ok(Self {
            name,
            align,
            words,
            edges,
            declared,
            written,
        })
    }

    // Support either link order. Never infer a target from a matching signature.
    pub fn resolve(&self, pc: u64, origins: &BTreeMap<String, u64>) -> Result<Vec<u32>> {
        let mut words = self.words.clone();
        for edge in &self.edges {
            let dest = *origins.get(&edge.target).ok_or("missing branch target")?;
            let delta = i128::from(dest) - i128::from(pc) - 4 * edge.index as i128;
            if delta % 4 != 0 || !(-(1 << 27)..1 << 27).contains(&delta) {
                return Err("direct call out of range".into());
            }
            *words.get_mut(edge.index).ok_or("call outside body")? =
                (if edge.link { 0x94000000 } else { 0x14000000 })
                    | ((delta / 4) as u32 & 0x03ffffff);
        }
        Ok(words)
    }
}

// Check all callees first. Reusing a declaration never adds permission.
pub fn check(root: &str, all: &BTreeMap<String, Procedure>) -> Result<()> {
    fn visit<'a>(
        name: &'a str,
        all: &'a BTreeMap<String, Procedure>,
        seen: &mut BTreeMap<&'a str, bool>,
    ) -> Result<u128> {
        let p = all
            .get(name)
            .ok_or_else(|| format!("missing procedure {name}"))?;
        match seen.get(name) {
            Some(true) => return Ok(p.declared),
            Some(false) => return Err("recursive call in procedure graph".into()),
            None => (),
        }
        seen.insert(name, false);
        let mut writes = p.written;
        for edge in &p.edges {
            writes |= visit(&edge.target, all, seen)?;
        }
        if writes != p.declared {
            return Err(format!(
                "{name}: expected caller clobbers {}",
                names(writes).join(", ")
            ));
        }
        seen.insert(name, true);
        Ok(writes)
    }
    if all.len() > 64 {
        return Err("expected at most 64 procedures".into());
    }
    let mut seen = BTreeMap::new();
    visit(root, all, &mut seen)?;
    if seen.len() != all.len() {
        return Err("unreachable machine procedure".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edge(index: usize, name: &str, link: bool) -> Edge {
        Edge {
            index,
            target: name.into(),
            link,
        }
    }

    fn body(name: &str, own: u128, mask: u128, edges: Vec<Edge>) -> Procedure {
        Procedure {
            name: name.into(),
            align: 4,
            words: vec![0; 3],
            declared: mask,
            written: own,
            edges,
        }
    }

    #[test]
    fn signed_displacements_start_at_the_branch() {
        let branch = body("root", 0, 0, vec![edge(1, "dest", true)]);
        let to = |addr| branch.resolve(0x10000000, &BTreeMap::from([("dest".into(), addr)]));
        assert_eq!(to(0x10000000).unwrap()[1], 0x97ffffff);
        assert_eq!(to(0x1000000c).unwrap()[1], 0x94000002);
        assert_eq!(to(0x08000004).unwrap()[1], 0x96000000);
        assert_eq!(to(0x18000000).unwrap()[1], 0x95ffffff);
        for bad in [0x08000000, 0x18000004, 0x10000005] {
            assert!(to(bad).is_err())
        }
    }

    #[test]
    fn shared_callees_propagate_effects_and_reject_cycles() {
        let mut all = BTreeMap::from([
            (
                "main".into(),
                body(
                    "main",
                    1,
                    7,
                    vec![edge(0, "leaf", true), edge(1, "mid", false)],
                ),
            ),
            (
                "mid".into(),
                body("mid", 2, 6, vec![edge(0, "leaf", false)]),
            ),
            ("leaf".into(), body("leaf", 4, 4, vec![])),
        ]);
        check("main", &all).unwrap();
        assert!(check("mid", &all).is_err());
        all.get_mut("main").unwrap().declared = 3;
        assert!(check("main", &all).unwrap_err().contains("clobbers"));
        all.get_mut("main").unwrap().declared = 7;
        all.get_mut("mid")
            .unwrap()
            .edges
            .push(edge(1, "main", true));
        assert!(check("main", &all).unwrap_err().contains("recursive"));
        all.remove("leaf");
        assert!(check("main", &all).unwrap_err().contains("missing"));
    }

    #[test]
    fn distinguish_returns_loops_and_fallthrough() {
        let ret = 0xd65f03c0;
        let nop = 0xd503201f;
        assert_eq!(reached(&[nop, 0x35ffffe0, ret], &[], &[None; 3]), Ok(0));
        assert!(reached(&[0x14000002, nop, ret], &[], &[None; 3]).is_err());
        assert!(reached(&[nop], &[], &[None]).is_err());
        assert!(reached(&[ret, 0], &[edge(1, "f", true)], &[None, Some(0)]).is_err());
        assert!(reached(&[0], &[edge(0, "f", true)], &[Some(0)]).is_err());
        assert_eq!(reached(&[0], &[edge(0, "f", false)], &[Some(0)]), Ok(0));
    }

    #[test]
    fn stack_operands_are_typed() {
        assert_eq!(stack("ldr x8,[sp,#24]").unwrap().unwrap().1, 1 << 8);
        assert_eq!(stack("str x8,[sp,#24]").unwrap().unwrap().1, 0);
        for bad in [
            "ldr x6,[sp,#20]",
            "str w18,[sp,#4]",
            "add x29,sp,#16",
            "stp x29,x30,[sp,#-24]!",
            "ldp x29,x30,[sp],#0",
        ] {
            assert!(stack(bad).is_err(), "{bad}");
        }
    }
}
