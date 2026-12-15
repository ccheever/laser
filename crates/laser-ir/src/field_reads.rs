//! Reuse a guarded integer projection as an ordinary scalar let.
//!
//! @ref LLP 0034.007#guarded-record-reads — the checker treats two field
//! reads as independent unknowns. Materialize one value in the shared IR so
//! that the program actually uses the same value the guard constrained.

use std::collections::BTreeMap;

use laser_syntax::{BinOp, ParamMode, UnaryOp};

use crate::ir::*;
use crate::types::*;

type Field = (LocalId, u32);
type Live = BTreeMap<Field, usize>;

#[derive(Clone, Copy)]
struct Guard {
    index: usize,
    peer: bool,
}

struct Group<'a> {
    site: usize,
    checked_use: bool,
    direct: Option<usize>,
    priority: Option<usize>,
    reads: Vec<&'a mut PureExpr>,
}

struct Plan<'a, 'd> {
    locals: &'d [LocalDecl],
    records: &'d [RecordDef],
    groups: Vec<Group<'a>>,
    sites: usize,
    bounds: Vec<Group<'a>>,
    comparisons: Vec<(usize, usize)>,
}

// When both sides are direct integer fields of the same record, neither
// projection can trap before evaluating the other. The normal eligibility
// checks apply to both (same root, ownership and parameter mode).
fn projection(expr: &PureExpr) -> Option<Field> {
    let PureExpr::FieldGet {
        base,
        field_idx,
        ty,
        ..
    } = expr
    else {
        return None;
    };
    let PureExpr::Local(root, Ty::Record(_), _) = **base else {
        return None;
    };
    ty.is_int().then_some((root, *field_idx))
}

impl<'a> Plan<'a, '_> {
    // A first read may move to immediately before the guard only when it
    // is unconditional. Never hoist the RHS of a short circuit. Later
    // occurrences may be conditional since they only read a scalar local.
    fn read(
        &mut self,
        expr: &'a mut PureExpr,
        live: &mut Live,
        guard: Option<Guard>,
        checked: bool,
    ) {
        match expr {
            PureExpr::FieldGet {
                base,
                field_idx,
                ty,
                ..
            } if ty.is_int() => {
                let PureExpr::Local(root, Ty::Record(_), _) = **base else {
                    return;
                };
                let key = (root, *field_idx);
                let direct = guard.filter(|g| !g.peer).map(|g| g.index);
                if let Some(&slot) = live.get(&key) {
                    let group = &mut self.groups[slot];
                    if checked {
                        group.checked_use = true;
                        group.priority = group.direct;
                    }
                    group.direct = group.direct.or(direct);
                    group.reads.push(expr);
                } else if let Some(guard) = guard {
                    live.insert(key, self.groups.len());
                    self.groups.push(Group {
                        site: guard.index,
                        checked_use: false,
                        direct,
                        priority: None,
                        reads: vec![expr],
                    });
                }
            }
            PureExpr::Binary { lhs, rhs, op, .. } => {
                // The left operand might trap before we reach the right one.
                let simple = matches!(
                    **lhs,
                    PureExpr::Int(..)
                        | PureExpr::Byte(..)
                        | PureExpr::Local(..)
                        | PureExpr::SliceLen { .. }
                );
                // @ref LLP 0034.007#paired-field-guards — the other side
                // supplies the bound even if it never occurs in arithmetic.
                let pair = if guard.is_some()
                    && matches!(op, BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge)
                {
                    projection(lhs)
                        .zip(projection(rhs))
                        .filter(|(a, b)| a.0 == b.0 && a != b)
                } else {
                    None
                };
                let rhs_guard = if pair.is_some() {
                    guard.map(|g| Guard { peer: true, ..g })
                } else if simple && !matches!(op, BinOp::And | BinOp::Or) {
                    guard
                } else {
                    None
                };
                let checked = checked
                    || matches!(
                        op,
                        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Rem
                    );
                self.read(lhs, live, guard, checked);
                self.read(rhs, live, rhs_guard, checked);
                if let Some((a, b)) = pair {
                    if let Some((&left, &right)) = live.get(&a).zip(live.get(&b)) {
                        self.comparisons.push((left, right));
                    }
                }
            }
            PureExpr::Unary { op, expr, .. } => {
                self.read(expr, live, guard, checked || *op == UnaryOp::Neg)
            }
            PureExpr::Cast { expr, .. } => self.read(expr, live, guard, checked),
            PureExpr::RecordLit { fields, .. } | PureExpr::SumLit { fields, .. } => {
                for field in fields {
                    self.read(field, live, None, false);
                }
            }
            _ => {}
        }
    }

    fn block(&mut self, body: &'a mut [IrStmt], live: &mut Live) {
        // @ref LLP 0043.014#guarded-count-revision — permit only the
        // immediately paired, checked write. This state never enters a child block.
        let mut pending = None;
        let mut saved_index = None;
        for stmt in body {
            let pair = pending.take();
            if pair.is_some() && !matches!(stmt, IrStmt::SliceStore { .. }) {
                live.clear();
            }
            if let IrStmt::FixedAsSlice {
                dst,
                array,
                field: Some(i),
                writable: true,
                ..
            } = *stmt
                && !live.is_empty()
                && stmt.fixed_view_len(self.locals, self.records).is_some()
                && self.locals[dst.0 as usize].is_temp
                && let Ty::Record(id) = self.locals[array.0 as usize].ty
                && self.records[id.0 as usize].natural_fixed_layout()
            {
                pending = Some((dst, array, i, saved_index.take()));
                continue;
            }
            saved_index = match stmt {
                IrStmt::Let { dst, value, .. }
                    if !live.is_empty() && self.locals[dst.0 as usize].is_temp =>
                {
                    projection(value).map(|key| (*dst, key))
                }
                _ => None,
            };
            match stmt {
                IrStmt::If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } => {
                    let guard = Guard {
                        index: self.sites,
                        peer: false,
                    };
                    self.sites += 1;
                    self.read(cond, live, Some(guard), false);
                    let mut yes = live.clone();
                    let mut no = live.clone();
                    self.block(then_body, &mut yes);
                    self.block(else_body, &mut no);
                    // A snapshot from either arm alone cannot dominate the join.
                    live.retain(|key, slot| {
                        yes.get(key) == Some(slot) && no.get(key) == Some(slot)
                    });
                }
                IrStmt::Return { value: None, .. } => {}
                IrStmt::Let { value, .. } => self.read(value, live, None, false),
                IrStmt::Return {
                    value: Some(value), ..
                }
                | IrStmt::Fail { value, .. } => {
                    self.read(value, live, None, false);
                }
                IrStmt::Assign { value, .. } | IrStmt::FieldAssign { value, .. } => {
                    self.read(value, live, None, false);
                    // Even a write through a different pointer parameter may
                    // overlap. Make no new assumptions about external callers.
                    live.clear();
                }
                IrStmt::SliceLoad { index, .. }
                | IrStmt::SliceReadLe { index, .. }
                | IrStmt::SliceEqAt { index, .. }
                | IrStmt::V128LoadU { index, .. }
                | IrStmt::SliceTail { off: index, .. }
                | IrStmt::SliceTake { len: index, .. }
                | IrStmt::CageLoad { offset: index, .. }
                | IrStmt::ArenaGet { index, .. } => self.read(index, live, None, true),
                IrStmt::SliceStore {
                    slice,
                    index,
                    value,
                    unchecked,
                    ..
                } => {
                    let index_local = match *index {
                        PureExpr::Local(id, ..) => Some(id),
                        _ => None,
                    };
                    self.read(index, live, None, true);
                    self.read(value, live, None, false);
                    if let Some((view, root, field, saved)) = pair
                        && view == *slice
                        && !*unchecked
                    {
                        live.retain(|&(r, i), _| r == root && i != field);
                        // The index was read before taking the loan. That
                        // read is checked even without a later increment.
                        if let Some((id, key)) = saved
                            && index_local == Some(id)
                            && let Some(&slot) = live.get(&key)
                        {
                            let group = &mut self.groups[slot];
                            group.checked_use = true;
                            group.priority = group.direct;
                        }
                    } else {
                        live.clear();
                    }
                }
                IrStmt::ArenaSet { index, value, .. } => {
                    self.read(index, live, None, true);
                    self.read(value, live, None, false);
                    live.clear();
                }
                IrStmt::Call { args, .. } | IrStmt::BuiltinCall { args, .. } => {
                    for (mode, arg) in args {
                        if *mode == ParamMode::In {
                            self.read(arg, live, None, false);
                        }
                    }
                    live.clear();
                }
                // Both Pilot and C evaluate counted bounds once on entry.
                // Only those reads can reuse a guard. A while condition and
                // loop invariants must still see edits made by the body.
                IrStmt::ForCounted {
                    start, end, body, ..
                } => {
                    self.read(start, live, None, true);
                    // @ref LLP 0041#counted-field-bounds — the checker requires
                    // an exact linear end expression. Reuse an existing guard,
                    // otherwise capture the direct, non-trapping read at entry.
                    if end.ty() == Ty::Scalar(ScalarTy::U32)
                        && projection(end).is_some_and(|key| !live.contains_key(&key))
                    {
                        self.bounds.push(Group {
                            site: self.sites,
                            checked_use: true,
                            direct: None,
                            priority: None,
                            reads: vec![end],
                        });
                    } else {
                        self.read(end, live, None, true);
                    }
                    self.sites += 1;
                    live.clear();
                    self.block(body, &mut Live::new());
                }
                IrStmt::While { body, .. } => {
                    live.clear();
                    self.block(body, &mut Live::new());
                }
                // Locks, pattern bindings, transfers and future effectful
                // statements are opaque boundaries in this transformation.
                _ => live.clear(),
            }
        }
    }
}

pub(crate) fn lower(module: &mut IrModule) {
    if module.has_errors() {
        return;
    }
    for f in &mut module.functions {
        if f.facets.raw || !f.locals.iter().any(|l| matches!(l.ty, Ty::Record(_))) {
            continue;
        }
        let mut plan = Plan {
            locals: &f.locals,
            records: if module.closed_calls {
                &module.records
            } else {
                &[]
            },
            groups: Vec::new(),
            sites: 0,
            bounds: Vec::new(),
            comparisons: Vec::new(),
        };
        plan.block(&mut f.body, &mut Live::new());
        let mut before = BTreeMap::<usize, Vec<IrStmt>>::new();
        // One hop only. Assign proof slots for the original arithmetic
        // uses first so a peer cannot crowd one out of the bounded pack.
        let mut needed = vec![false; plan.groups.len()];
        for (a, b) in plan.comparisons {
            needed[a] |= plan.groups[b].checked_use;
            needed[b] |= plan.groups[a].checked_use;
        }
        let mut selected: Vec<_> = plan
            .groups
            .into_iter()
            .enumerate()
            .filter_map(|(i, g)| (g.checked_use || needed[i]).then_some(g))
            .collect();
        // An early right-hand read can also become an independent guard
        // later. Preserve the old guard order even when both are checked.
        selected.sort_by_key(|g| (g.priority.unwrap_or(usize::MAX), !g.checked_use));
        // Preserve the existing guard allocation when the proof pack is full.
        for group in selected.into_iter().chain(plan.bounds) {
            let first = &*group.reads[0];
            let PureExpr::FieldGet {
                base,
                record,
                field_idx,
                ..
            } = first
            else {
                unreachable!()
            };
            let PureExpr::Local(root, _, _) = **base else {
                unreachable!()
            };
            let local = &f.locals[root.0 as usize];
            let def = &module.records[record.0 as usize];
            if def.ownership != OwnershipKind::Copy
                || local.is_project
                || local.mode == ParamMode::Out
            {
                continue;
            }
            let dst = LocalId(f.locals.len() as u32);
            let name = format!(
                "snapshot({}.{})",
                local.name, def.fields[*field_idx as usize].name
            );
            let ty = first.ty();
            let span = first.span();
            f.locals.push(LocalDecl {
                id: dst,
                name,
                ty,
                is_temp: true,
                field_snapshot: true,
                is_mut: false,
                is_param: false,
                is_project: false,
                mode: ParamMode::In,
                span,
            });
            before.entry(group.site).or_default().push(IrStmt::Let {
                dst,
                value: first.clone(),
                span,
            });
            for expr in group.reads {
                *expr = PureExpr::Local(dst, ty, expr.span());
            }
        }
        if !before.is_empty() {
            insert(&mut f.body, &mut 0, &mut before);
            assert!(before.is_empty());
        }
    }
}

fn insert(body: &mut Vec<IrStmt>, site: &mut usize, before: &mut BTreeMap<usize, Vec<IrStmt>>) {
    insert_with_guard(body, site, before, &mut 0);
}

fn insert_with_guard(
    body: &mut Vec<IrStmt>,
    site: &mut usize,
    before: &mut BTreeMap<usize, Vec<IrStmt>>,
    guard_len: &mut usize,
) {
    let mut out = Vec::with_capacity(body.len());
    let boundary = *guard_len;
    for (index, mut stmt) in std::mem::take(body).into_iter().enumerate() {
        if matches!(stmt, IrStmt::If { .. } | IrStmt::ForCounted { .. }) {
            if let Some(lets) = before.remove(site) {
                out.extend(lets);
            }
            *site += 1;
        }
        match &mut stmt {
            IrStmt::If {
                then_body,
                else_body,
                ..
            } => {
                insert(then_body, site, before);
                insert(else_body, site, before);
            }
            IrStmt::ForCounted { body, .. } => insert(body, site, before),
            IrStmt::While {
                body, guard_len, ..
            } => insert_with_guard(body, site, before, guard_len),
            _ => {}
        }
        out.push(stmt);
        if index + 1 == boundary {
            *guard_len = out.len();
        }
    }
    *body = out;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example(condition: &str, change: &str) -> IrModule {
        let source = format!(
            "record Counter:
  n: u32
  limit: u32
pub fn dec(edit a: Counter, edit b: Counter, flag: bool, edit slots: Slice[u32]) -> u32:
  facets no_gc
  if {condition}: return 0
  {change}
  return a.n-1
"
        );
        let beam = laser_syntax::compact::lower(&source).unwrap();
        let m = crate::elaborate_source("fields", &beam);
        assert!(!m.has_errors(), "{source} {:?}", m.diagnostics);
        m
    }

    fn transformed(m: &IrModule) -> bool {
        m.functions[0].locals.iter().any(|l| l.field_snapshot)
    }

    #[test]
    fn never_hoist_across_short_circuit_or_possible_write() {
        assert!(transformed(&example("0==a.n", "")));
        assert!(!transformed(&example("flag and a.n==0", "")));
        assert!(!transformed(&example("flag or a.n==0", "")));
        assert!(!transformed(&example("b.n+1==a.n", "")));
        // The first use is safe even if the second parameter aliases the
        // first. No derived fact may survive a write through either one.
        for write in ["b.n=0", "slots[0]=0"] {
            let m = example("a.n==0", &format!("let n=a.n-1\n  {write}"));
            assert!(transformed(&m));
            let Some(IrStmt::Return {
                value: Some(PureExpr::Binary { lhs, .. }),
                ..
            }) = m.functions[0].body.last()
            else {
                panic!("missing final subtraction")
            };
            assert!(matches!(**lhs, PureExpr::FieldGet { .. }), "{write}");
        }
    }

    #[test]
    fn a_count_only_survives_its_own_adjacent_checked_store() {
        let src = "record Counter:
  buf: FixedArray[u8,16]
  n: u32
fn put(edit a:Counter, edit b:Counter, flag:bool, edit slots:Slice[u8]) -> u32:
  facets no_gc
  if flag and a.n>=16: return 0
  a.buf[0]=1
  return a.n+1
";
        let beam = laser_syntax::compact::lower(src).unwrap();
        let mut m = crate::elaborate_k("pair", &beam, &[], None).0;
        assert!(!m.has_errors(), "{:?}", m.diagnostics);
        assert!(!transformed(&m));
        let body = &mut m.functions[0].body;
        let IrStmt::If { cond, .. } = &mut body[0] else {
            panic!()
        };
        let PureExpr::Binary { rhs, .. } = cond else {
            panic!()
        };
        *cond = rhs.as_ref().clone();
        let at = body
            .iter()
            .position(|s| matches!(s, IrStmt::SliceStore { .. }))
            .unwrap();
        for case in [
            "mismatch",
            "unchecked",
            "other root",
            "intervening",
            "paired",
        ] {
            let mut trial = m.clone();
            let body = &mut trial.functions[0].body;
            let IrStmt::SliceStore {
                slice, unchecked, ..
            } = &mut body[at]
            else {
                panic!()
            };
            match case {
                "mismatch" => *slice = LocalId(3),
                "unchecked" => *unchecked = true,
                "other root" => {
                    let IrStmt::FixedAsSlice { array, .. } = &mut body[at - 1] else {
                        panic!()
                    };
                    *array = LocalId(1);
                }
                "intervening" => body.insert(at, body[0].clone()),
                _ => {}
            }
            lower(&mut trial);
            assert_eq!(transformed(&trial), case == "paired", "{case}");
        }
    }

    #[test]
    fn no_snapshots_of_raw_projected_out_or_owned_storage() {
        // Obtain a valid, untransformed IR, then vary one eligibility
        // condition at a time, including shapes source checks may reject.
        let mut m = example("flag and a.n>=a.limit", "");
        assert!(!transformed(&m));
        let IrStmt::If { cond, .. } = &mut m.functions[0].body[0] else {
            panic!()
        };
        let PureExpr::Binary { rhs, .. } = cond else {
            panic!()
        };
        *cond = rhs.as_ref().clone();
        for i in 0..5 {
            let mut changed = m.clone();
            match i {
                0 => changed.functions[0].facets.raw = true,
                1 => changed.functions[0].locals[0].is_project = true,
                2 => changed.functions[0].locals[0].mode = ParamMode::Out,
                3 => changed.records[0].ownership = OwnershipKind::AffineRaii,
                _ => {}
            }
            lower(&mut changed);
            assert_eq!(transformed(&changed), i == 4, "case {i}");
        }
    }

    #[test]
    fn only_pair_unconditional_direct_projections_needed_by_a_check() {
        let snapshots = |condition: &str, result: &str| {
            let source = format!(
                "record Span:
  low: u32
  high: u32
pub fn next(a: Span, b: Span, flag: bool) -> u32:
  facets no_gc
  if {condition}: return 0
  return {result}
"
            );
            let beam = laser_syntax::compact::lower(&source).unwrap();
            let m = crate::elaborate_source("pair", &beam);
            assert!(!m.has_errors(), "{:?}", m.diagnostics);
            m.functions[0]
                .locals
                .iter()
                .filter(|l| l.field_snapshot)
                .count()
        };
        assert_eq!(snapshots("a.low>=a.high", "a.low+1"), 2);
        assert_eq!(snapshots("a.high<=a.low", "a.low+1"), 2);
        assert_eq!(snapshots("a.high<=a.low or flag", "a.low+1"), 2);
        assert_eq!(snapshots("flag or a.high<=a.low", "a.low+1"), 0);
        assert_eq!(snapshots("flag and a.high<=a.low", "a.low+1"), 0);
        assert_eq!(snapshots("b.high<=a.low", "a.low+1"), 0);
        assert_eq!(snapshots("a.high+1<=a.low", "a.low+1"), 0);
        assert_eq!(snapshots("a.high<=a.low", "a.low"), 0);
    }

    #[test]
    fn counted_bounds_are_evaluated_once_while_conditions_observe_edits() {
        let src = "record Limits:
  start: u32
  end: u32
pub fn adjust(edit w: Limits) -> u32:
  facets no_gc, fuel
  if w.end>100: return 0
  if w.start>=w.end: return 0
  for i in w.start..<w.end:
    w.end=0
  if w.end>100: return 0
  while w.end>0:
    w.end=0
  return w.end
";
        let lower_source = |src: &str| {
            let beam = laser_syntax::compact::lower(src).unwrap();
            let m = crate::elaborate_source("limits", &beam);
            assert!(!m.has_errors(), "{:?}", m.diagnostics);
            m
        };
        for edit in [false, true] {
            let changed = src.replace("  for i", "  w.end=7\n  for i");
            let m = lower_source(if edit { &changed } else { src });
            let f = &m.functions[0];
            let (start, end) = f
                .body
                .iter()
                .find_map(|s| match s {
                    IrStmt::ForCounted { start, end, .. } => Some((start, end)),
                    _ => None,
                })
                .unwrap();
            assert_eq!(matches!(start, PureExpr::FieldGet { .. }), edit);
            if !edit {
                assert!(
                    matches!(start, PureExpr::Local(id,..) if f.locals[id.0 as usize].field_snapshot)
                );
            }
            let PureExpr::Local(id, ..) = end else {
                panic!("missing end snapshot")
            };
            assert!(f.locals[id.0 as usize].field_snapshot);
            if edit {
                // The earlier guard constrained the old value. Capture the
                // new value only after the write, before entering the loop.
                assert!(f.body.windows(3).any(|stmts| matches!(stmts, [
                    IrStmt::FieldAssign { .. },
                    IrStmt::Let { dst, value: PureExpr::FieldGet { .. }, .. },
                    IrStmt::ForCounted { .. }
                ] if dst == id)));
            }
            let cond = f
                .body
                .iter()
                .find_map(|s| match s {
                    IrStmt::While { cond, .. } => Some(cond),
                    _ => None,
                })
                .unwrap();
            assert!(
                matches!(cond,PureExpr::Binary{lhs,..} if matches!(**lhs,PureExpr::FieldGet{..}))
            );
        }
    }
}
