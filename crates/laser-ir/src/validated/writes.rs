//! @ref LLP 0049.009.002#revision — passing edit authority ends
//! validation even if the current implementation happens to do nothing.
use super::*;
use crate::laws::{Cut, Part};

// @ref LLP 0049.010.001#revision — the ID binds a validation.
// A separate footprint determines which writes could invalidate it.
#[derive(Default)]
pub(super) struct Places(BTreeMap<LocalId, (LocalId, Part)>);

impl Places {
    pub(super) fn new(f: &IrFunction) -> Result<Self, Diagnostic> {
        let mut result = Self::default();
        let mut defs = vec![0usize; f.locals.len()];
        crate::loop_writes::visit_bindings(&f.body, &mut |id| defs[id.0 as usize] += 1);
        if f.params.iter().any(|&p| {
            matches!(f.locals[p.0 as usize].ty, Ty::Slice { .. }) && defs[p.0 as usize] != 0
        }) {
            return Err(error(
                f.header_span,
                "validation cannot follow a rebound slice parameter",
            ));
        }
        if !f.body.iter().any(|s| {
            matches!(
                s,
                IrStmt::SliceTake { writable: true, .. } | IrStmt::SliceTail { writable: true, .. }
            )
        }) {
            return Ok(result);
        }
        // Recheck after rewriting as well. A reused ID cannot identify
        // a single temporary-to-let move. The unique read must be that
        // let, whose entire right-hand side is the temporary itself.
        let mut reads = vec![0usize; f.locals.len()];
        for s in &f.body {
            let mut used = BTreeSet::new();
            crate::local_reads::collect_read_locals_stmts(std::slice::from_ref(s), &mut used, true);
            for id in used {
                reads[id.0 as usize] += 1;
            }
        }
        // Only at function level. A let in a loop can be executed
        // multiple times with a different range under the same ID.
        for pair in f.body.windows(2) {
            use IrStmt::*;
            let Let {
                dst,
                value: PureExpr::Local(tmp, ty, _),
                ..
            } = &pair[1]
            else {
                continue;
            };
            let local = &f.locals[dst.0 as usize];
            if local.is_mut
                || local.is_temp
                || local.is_param
                || local.is_project
                || local.ty != *ty
                || defs[dst.0 as usize] != 1
                || defs[tmp.0 as usize] != 1
                || reads[tmp.0 as usize] != 1
                || f.locals[tmp.0 as usize].ty != *ty
                || !f.locals[tmp.0 as usize].is_temp
            {
                continue;
            }
            let (temp, root, expr, prefix) = match &pair[0] {
                SliceTake {
                    dst,
                    slice,
                    len,
                    writable: true,
                    unchecked: false,
                    ..
                } => (dst, slice, len, true),
                SliceTail {
                    dst,
                    slice,
                    off,
                    writable: true,
                    unchecked: false,
                    ..
                } => (dst, slice, off, false),
                _ => continue,
            };
            if temp != tmp || !editable(f, *root) || f.locals[root.0 as usize].ty != *ty {
                continue;
            }
            let Some(cut) = Cut::stable(f, expr) else {
                continue;
            };
            if let Cut::Local(id) = cut {
                let slot = &f.locals[id.0 as usize];
                if defs[id.0 as usize] != usize::from(!slot.is_param) {
                    continue;
                }
            }
            let part = if prefix {
                Part::Prefix(Some(cut))
            } else {
                Part::Suffix(Some(cut))
            };
            result.0.insert(*dst, (*root, part));
            result.0.insert(*tmp, (*root, part));
        }
        Ok(result)
    }

    pub(super) fn known(&self, id: LocalId) -> bool {
        self.0.contains_key(&id)
    }

    fn footprint(&self, f: &IrFunction, id: LocalId) -> Option<(LocalId, Part)> {
        if editable(f, id) {
            Some((id, Part::Whole))
        } else {
            self.0.get(&id).copied()
        }
    }
}

pub(super) fn editable(f: &IrFunction, id: LocalId) -> bool {
    let p = &f.locals[id.0 as usize];
    p.is_param
        && !p.is_project
        && p.mode == ParamMode::InOut
        && matches!(
            p.ty,
            Ty::Slice {
                writable: true,
                elem: ScalarTy::U8 | ScalarTy::U32 | ScalarTy::U64
            }
        )
}

#[derive(Clone, Default)]
pub(super) struct Facts {
    valid: BTreeSet<Validation>,
    // Diagnostic only. Keep one possible cause along a reaching path.
    pub(super) invalidated: BTreeMap<Validation, Span>,
}

impl FromIterator<Validation> for Facts {
    fn from_iter<T: IntoIterator<Item = Validation>>(iter: T) -> Self {
        Self {
            valid: iter.into_iter().collect(),
            ..Self::default()
        }
    }
}

impl Facts {
    pub(super) fn insert(&mut self, v: Validation) {
        self.invalidated.remove(&v);
        self.valid.insert(v);
    }

    pub(super) fn contains(&self, v: &Validation) -> bool {
        self.valid.contains(v)
    }

    pub(super) fn intersect(&mut self, other: Self) {
        self.valid.retain(|v| other.valid.contains(v));
        self.invalidated.extend(other.invalidated);
    }

    fn kill(&mut self, f: &IrFunction, places: &Places, root: Option<LocalId>, span: Span) {
        let written = root.and_then(|id| places.footprint(f, id));
        self.valid.retain(|v| {
            let stale = v.inputs.iter().any(|&p| {
                let Some((r, part)) = places.footprint(f, p) else {
                    return false;
                };
                written.is_none_or(|(w, side)| w == r && !part.separate(side))
            });
            if stale {
                self.invalidated.insert(v.clone(), span);
            }
            !stale
        });
    }

    pub(super) fn write(&mut self, f: &IrFunction, places: &Places, stmt: &IrStmt) {
        use IrStmt::*;
        match stmt {
            SliceStore { slice, span, .. } => self.kill(f, places, Some(*slice), *span),
            SliceTake {
                dst,
                slice,
                writable: true,
                span,
                ..
            }
            | SliceTail {
                dst,
                slice,
                writable: true,
                span,
                ..
            } => {
                let id = if places.known(*dst) { *dst } else { *slice };
                self.kill(f, places, Some(id), *span);
            }
            Assign { dst, span, .. } if places.footprint(f, *dst).is_some() => {
                self.kill(f, places, Some(*dst), *span)
            }
            WithLock {
                mutable: true,
                root,
                span,
                ..
            } => self.kill(f, places, Some(*root), *span),
            Call { args, span, .. }
            | BuiltinCall { args, span, .. }
            | Tailcall { args, span, .. } => {
                for (mode, arg) in args {
                    if *mode != ParamMode::In {
                        let root = match arg {
                            PureExpr::Local(id, ..) => Some(*id),
                            _ => None,
                        };
                        self.kill(f, places, root, *span);
                    }
                }
            }
            // No root provenance for nested storage or projected writes.
            // The known independent case is limited to whole edit slices.
            FieldAssign { span, .. }
            | ArenaAsSlice {
                writable: true,
                span,
                ..
            }
            | FixedAsSlice {
                writable: true,
                span,
                ..
            }
            | ArenaPush { span, .. }
            | ArenaPop { span, .. }
            | ArenaClear { span, .. }
            | ArenaFill { span, .. }
            | ArenaSet { span, .. }
            | PoolInsert { span, .. }
            | PoolUpdate { span, .. }
            | PoolRemove { span, .. }
            | CageStoreBarrier { span, .. } => self.kill(f, places, None, *span),

            // Local value changes cannot write a slice element. Structured
            // statements have their own recursive transfer rules below.
            Let { .. }
            | Assign { .. }
            | SliceLoad { .. }
            | SliceEqAt { .. }
            | SliceTake {
                writable: false, ..
            }
            | SliceTail {
                writable: false, ..
            }
            | SliceReadLe { .. }
            | ArenaAsSlice {
                writable: false, ..
            }
            | FixedAsSlice {
                writable: false, ..
            }
            | V128LoadU { .. }
            | V128Or { .. }
            | V128AllAscii { .. }
            | ArenaNew { .. }
            | ArenaGet { .. }
            | PoolNew { .. }
            | PoolGet { .. }
            | PoolIsLive { .. }
            | CageLoad { .. }
            | WithLock { mutable: false, .. }
            | If { .. }
            | ForCounted { .. }
            | While { .. }
            | Match { .. }
            | SwitchInt { .. }
            | Return { .. }
            | Fail { .. }
            | Break(_)
            | Continue(_)
            | Give { .. }
            | DropLocal { .. } => {}
        }
    }

    // The lowered while guard is part of the body. Visit every arm
    // regardless of its exit, including the paths ending in continue.
    pub(super) fn subtract_writes(&mut self, f: &IrFunction, places: &Places, body: &[IrStmt]) {
        use IrStmt::*;
        for s in body {
            if self.valid.is_empty() {
                return;
            }
            self.write(f, places, s);
            match s {
                If {
                    then_body,
                    else_body,
                    ..
                } => {
                    self.subtract_writes(f, places, then_body);
                    self.subtract_writes(f, places, else_body);
                }
                While { body, .. } | ForCounted { body, .. } => {
                    self.subtract_writes(f, places, body)
                }
                WithLock {
                    init_call, body, ..
                } => {
                    if let Some(init) = init_call {
                        self.subtract_writes(f, places, std::slice::from_ref(init));
                    }
                    self.subtract_writes(f, places, body);
                }
                Match { arms, .. } => {
                    for arm in arms {
                        self.subtract_writes(f, places, &arm.body);
                    }
                }
                SwitchInt { arms, default, .. } => {
                    for arm in arms {
                        self.subtract_writes(f, places, &arm.body);
                    }
                    self.subtract_writes(f, places, default);
                }
                _ => {}
            }
        }
    }
}
