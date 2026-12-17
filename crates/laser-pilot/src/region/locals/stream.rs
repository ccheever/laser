//! @ref LLP 0049.004#revision — one forward traversal. Advance
//! once per surviving iteration. No load precedes a source length guard.
use super::*;
use IrStmt::*;
use PureExpr::{Binary, Int, Local, SliceLen};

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
        if !matches!(**lhs,SliceLen{slice,..} if slice==self.view)
            || !matches!(**rhs,Int(n,U32,..) if n==k)
            || !matches!((exit(then_body,else_body)?,finish),(Int(a,U64,..),Int(b,U64,..)) if a==b)
            || k * 2 != loads.len() as i128
        {
            return Err("seed guard, prefix, loop start and short return must agree".into());
        }
        let r = self.count;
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
            if *slice != self.view || *i != j as i128 {
                return Err("expected consecutive seed indices".into());
            }
            let target = consumer(self.f, *dst, pair.get(1))?;
            self.emit(format!("ldr {}, [{}], #8", self.slot(target)?, self.cursor));
        }
        self.emit(format!("subs x{r}, x{r}, #1"));
        self.emit("b.eq done".into());
        Ok(())
    }

    fn statements<'b>(
        &mut self,
        mut stmts: &'b [IrStmt],
        iv: Option<LocalId>,
    ) -> Result<Vec<&'b PureExpr>> {
        let stores = stmts
            .iter()
            .filter(|s| matches!(s, SliceStore { .. }))
            .count();
        let mut advanced = false;
        let mut exits = Vec::new();
        while let Some((stmt, rest)) = stmts.split_first() {
            stmts = rest;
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
                } if !advanced && *slice == self.view && iv.is_some_and(|i| at(index, i)) => {
                    let target = consumer(self.f, *dst, rest.first())?;
                    advanced = stores == 0;
                    let update = if advanced { ", #8" } else { "" };
                    self.emit(format!(
                        "ldr {}, [{}]{update}",
                        self.slot(target)?,
                        self.cursor
                    ));
                    stmts = &rest[1..];
                }
                SliceStore {
                    slice,
                    index,
                    value,
                    ..
                } if !advanced && *slice == self.view && iv.is_some_and(|i| at(index, i)) => {
                    self.store(value)?;
                    advanced = true;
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
        if iv.is_some() && !advanced {
            return Err("expected a forward stream access".into());
        }
        Ok(exits)
    }
}

pub(super) fn lower(
    module: &IrModule,
    f: &IrFunction,
    pins: &BTreeMap<LocalId, usize>,
) -> Result<String> {
    let [
        header @ ..,
        ForCounted {
            iv,
            start: Int(k, U32, ..),
            end: SliceLen { slice, .. },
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
        return Err("expected a counted loop to a slice length followed by a u64 return".into());
    };
    // The private site can return a local in place. Never let a
    // different return path claim that register as scratch.
    let output = match finish {
        Local(id, U64, ..) if *k == 0 && !body.iter().any(|s| matches!(s, If { .. })) => Some(*id),
        _ => None,
    };
    let mut p = Project::new(module, f, *iv, output, pins)?;
    if !invariants.is_empty() || p.view != *slice || !(0..=u32::MAX as i128).contains(k) {
        return Err("expected an unannotated forward stream loop".into());
    }
    let r = p.count;
    if *k == 0 {
        p.statements(header, None)?;
    }
    p.emit(format!("lsr w{r}, w{r}, #0"));
    p.emit(format!("cbz x{r}, done"));
    if *k != 0 {
        p.seed(header, *k, finish)?;
    }
    p.listing += "  loop:\n";
    let exits = p.statements(body, Some(*iv))?;
    p.emit(format!("subs x{r}, x{r}, #1"));
    p.emit("b.ne loop".into());
    p.listing += "  done:\n";
    p.finish(finish)?;
    for (i, e) in exits.into_iter().enumerate() {
        p.listing += &format!("  exit_{i}:\n");
        p.finish(e)?;
    }
    Ok(p.listing)
}
