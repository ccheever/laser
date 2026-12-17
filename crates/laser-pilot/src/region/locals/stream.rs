//! @ref LLP 0049.005#revision — one advance per view and
//! surviving iteration. All length guards precede every access.
use super::*;
use IrStmt::*;
use PureExpr::{Binary, Int, Local, SliceLen};
use std::collections::BTreeSet;

enum Phase<'a> {
    Init(&'a PureExpr),
    Body(LocalId),
}

fn exit<'a>(body: &'a [IrStmt], other: &[IrStmt]) -> Result<&'a PureExpr> {
    match (body, other) {
        ([Return { value: Some(e), .. }], []) => Ok(e),
        _ => Err("expected a single early return".into()),
    }
}

fn consumer(f: &IrFunction, temp: LocalId, next: Option<&IrStmt>) -> Result<LocalId> {
    match next {
        Some(
            Let {
                dst,
                value: Local(src, U64, ..),
                ..
            }
            | Assign {
                dst,
                value: Local(src, U64, ..),
                ..
            },
        ) if *src == temp && f.locals[temp.0 as usize].is_temp => Ok(*dst),
        _ => Err("bind the load or helper result directly to a u64 local".into()),
    }
}

fn at(index: &PureExpr, iv: LocalId) -> bool {
    matches!(index,Local(i,U32,..) if *i==iv)
}

impl Project<'_> {
    fn seed(&mut self, header: &[IrStmt], k: i128, finish: &PureExpr) -> Result<()> {
        let (&view, &v) = self.views.first_key_value().ok_or("missing seed view")?;
        let [
            If {
                cond:
                    Binary {
                        op: BinOp::Lt,
                        lhs,
                        rhs,
                        ..
                    },
                then_body,
                else_body,
                ..
            },
            loads @ ..,
        ] = header
        else {
            return Err("expected a length guard before seeded loads".into());
        };
        if !matches!(**lhs,SliceLen{slice,..} if slice==view)
            || !matches!(**rhs,Int(n,U32,..) if n==k)
            || !matches!((exit(then_body,else_body)?,finish),(Int(a,U64,..),Int(b,U64,..)) if a==b)
            || k * 2 != loads.len() as i128
        {
            return Err("seed guard, prefix, loop start and short return must agree".into());
        }
        let r = v.count;
        for _ in 1..k {
            self.emit(format!("subs x{r}, x{r}, #1"));
            self.emit("b.eq done".into());
        }
        for (j, pair) in loads.chunks_exact(2).enumerate() {
            let SliceLoad {
                dst,
                slice,
                index: Int(i, U32, ..),
                ..
            } = &pair[0]
            else {
                return Err("expected constant seed index".into());
            };
            if *slice != view || *i != j as i128 {
                return Err("expected consecutive seed indices".into());
            }
            let target = consumer(self.f, *dst, pair.get(1))?;
            self.emit(format!("ldr {}, [x{}], #8", self.slot(target)?, v.base));
        }
        self.emit(format!("subs x{r}, x{r}, #1"));
        self.emit("b.eq done".into());
        Ok(())
    }

    fn statements<'b>(
        &mut self,
        mut stmts: &'b [IrStmt],
        phase: Phase<'_>,
    ) -> Result<Vec<&'b PureExpr>> {
        let (iv, end) = match phase {
            Phase::Init(e) => (None, Some(e)),
            Phase::Body(i) => (Some(i), None),
        };
        let mut lengths = bounds::Bounds::default();
        let stores: BTreeSet<_> = stmts
            .iter()
            .filter_map(|s| match s {
                SliceStore { slice, .. } => Some(*slice),
                _ => None,
            })
            .collect();
        let mut advanced = BTreeSet::new();
        let mut exits = Vec::new();
        while let Some((stmt, rest)) = stmts.split_first() {
            stmts = rest;
            if end.is_some() && lengths.record(stmt)? {
                continue;
            }
            match stmt {
                Let { dst, value, .. } | Assign { dst, value, .. } => {
                    self.assignment(*dst, value)?
                }
                Call {
                    dst: Some(dst),
                    callee,
                    args,
                    is_try: false,
                    on_err_drops,
                    ..
                } if on_err_drops.is_empty() => {
                    let target = consumer(self.f, *dst, rest.first())?;
                    self.helper(target, *callee, args)?;
                    stmts = &rest[1..];
                }
                SliceLoad {
                    dst, slice, index, ..
                } if !advanced.contains(slice) && iv.is_some_and(|i| at(index, i)) => {
                    let v = self.views.get(slice).ok_or("unbound input view")?;
                    let target = consumer(self.f, *dst, rest.first())?;
                    let update = if stores.contains(slice) {
                        ""
                    } else {
                        advanced.insert(*slice);
                        ", #8"
                    };
                    self.emit(format!("ldr {}, [x{}]{update}", self.slot(target)?, v.base));
                    stmts = &rest[1..];
                }
                SliceStore {
                    slice,
                    index,
                    value,
                    ..
                } if iv.is_some_and(|i| at(index, i)) && advanced.insert(*slice) => {
                    let v = self.views.get(slice).ok_or("unbound output view")?;
                    if !v.writable {
                        return Err("store through a read-only view".into());
                    }
                    self.store(value, v.base)?;
                }
                SliceStore { .. } | SliceLoad { .. } => {
                    return Err("expected current index before the cursor advances".into());
                }
                If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } if iv.is_some() => {
                    self.test(cond, &format!("exit_{}", exits.len()))?;
                    exits.push(exit(then_body, else_body)?);
                }
                _ => return Err("unsupported statement for local placement".into()),
            }
        }
        if let Some(end) = end {
            lengths.check(end, &self.views)?;
        } else if !advanced.iter().eq(self.views.keys()) {
            return Err("expected a forward access on every view".into());
        }
        Ok(exits)
    }
}

pub(super) fn lower(module: &IrModule, f: &IrFunction, choices: &Choices) -> Result<String> {
    let [
        header @ ..,
        ForCounted {
            iv,
            start: Int(k, U32, ..),
            end,
            invariants,
            body,
            ..
        },
        Return {
            value: Some(finish),
            ..
        },
    ] = f.body.as_slice()
    else {
        return Err("expected a counted loop followed by a u64 return".into());
    };
    // The private site can return a local in place. Never let a
    // different return path claim that register as scratch.
    let output = match finish {
        Local(id, U64, ..) if *k == 0 && !body.iter().any(|s| matches!(s, If { .. })) => Some(*id),
        _ => None,
    };
    let mut p = Project::new(module, f, *iv, output, choices)?;
    if !invariants.is_empty() || !(0..=u32::MAX as i128).contains(k) {
        return Err("expected an unannotated forward stream loop".into());
    }
    if *k == 0 {
        p.statements(header, Phase::Init(end))?;
    } else if p.views.len() != 1
        || !matches!(end, SliceLen{slice,..} if p.views.contains_key(slice))
    {
        return Err("seeded placement needs a single view length".into());
    }
    let counts = match choices.shared {
        Some(r) => vec![r],
        None => p.views.values().map(|v| v.count).collect(),
    };
    for r in &counts {
        p.emit(format!("lsr w{r}, w{r}, #0"));
    }
    // The last decrement supplies the flags for the back edge.
    // Every other count must be checked on each visit.
    p.emit(format!("cbz x{}, done", counts[0]));
    if *k != 0 {
        p.seed(header, *k, finish)?;
    }
    p.listing += "  loop:\n";
    for r in &counts[1..] {
        p.emit(format!("cbz x{r}, done"));
    }
    let exits = p.statements(body, Phase::Body(*iv))?;
    for r in counts.iter().rev() {
        p.emit(format!("subs x{r}, x{r}, #1"));
    }
    p.emit("b.ne loop".into());
    p.listing += "  done:\n";
    p.finish(finish)?;
    for (i, e) in exits.into_iter().enumerate() {
        p.listing += &format!("  exit_{i}:\n");
        p.finish(e)?;
    }
    Ok(p.listing)
}
