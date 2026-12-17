//! @ref LLP 0049.009.002#revision — passing edit authority ends
//! validation even if the current implementation happens to do nothing.
use super::*;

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

    fn kill(&mut self, f: &IrFunction, root: Option<LocalId>, span: Span) {
        let param = root.filter(|&id| editable(f, id));
        self.valid.retain(|v| {
            let stale = v
                .inputs
                .iter()
                .any(|&p| editable(f, p) && param.is_none_or(|id| id == p));
            if stale {
                self.invalidated.insert(v.clone(), span);
            }
            !stale
        });
    }

    pub(super) fn write(&mut self, f: &IrFunction, stmt: &IrStmt) {
        use IrStmt::*;
        match stmt {
            SliceStore { slice, span, .. }
            | SliceTake {
                slice,
                span,
                writable: true,
                ..
            }
            | SliceTail {
                slice,
                span,
                writable: true,
                ..
            } => self.kill(f, Some(*slice), *span),
            Assign { dst, span, .. } if editable(f, *dst) => self.kill(f, Some(*dst), *span),
            WithLock {
                mutable: true,
                root,
                span,
                ..
            } => self.kill(f, Some(*root), *span),
            Call { args, span, .. }
            | BuiltinCall { args, span, .. }
            | Tailcall { args, span, .. } => {
                for (mode, arg) in args {
                    if *mode != ParamMode::In {
                        let root = match arg {
                            PureExpr::Local(id, ..) => Some(*id),
                            _ => None,
                        };
                        self.kill(f, root, *span);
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
            | CageStoreBarrier { span, .. } => self.kill(f, None, *span),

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
    pub(super) fn subtract_writes(&mut self, f: &IrFunction, body: &[IrStmt]) {
        use IrStmt::*;
        for s in body {
            if self.valid.is_empty() {
                return;
            }
            self.write(f, s);
            match s {
                If {
                    then_body,
                    else_body,
                    ..
                } => {
                    self.subtract_writes(f, then_body);
                    self.subtract_writes(f, else_body);
                }
                While { body, .. } | ForCounted { body, .. } => self.subtract_writes(f, body),
                WithLock {
                    init_call, body, ..
                } => {
                    if let Some(init) = init_call {
                        self.subtract_writes(f, std::slice::from_ref(init));
                    }
                    self.subtract_writes(f, body);
                }
                Match { arms, .. } => {
                    for arm in arms {
                        self.subtract_writes(f, &arm.body);
                    }
                }
                SwitchInt { arms, default, .. } => {
                    for arm in arms {
                        self.subtract_writes(f, &arm.body);
                    }
                    self.subtract_writes(f, default);
                }
                _ => {}
            }
        }
    }
}
