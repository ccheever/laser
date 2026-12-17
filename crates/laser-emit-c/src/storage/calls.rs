//! @ref LLP 0049.009.000#revision — borrow projections for one call.
//! Preserve the checked module's ABI, including separate failure status.
use super::{Context, Frame, Kind, Param, Result, Signature, Values};
use laser_ir::{IrModule, ScalarTy, Ty};
use laser_syntax::{ParamMode, compact::storage::Argument};
use std::{collections::BTreeMap, fmt::Write};

fn bits(s: ScalarTy) -> Result<u8> {
    match s {
        ScalarTy::U32 => Ok(32),
        ScalarTy::U64 => Ok(64),
        _ => Err("expected u32 or u64 storage element".into()),
    }
}

pub(super) fn imports<'s>(
    m: &'s IrModule,
    names: &[&'s str],
) -> Result<BTreeMap<&'s str, Signature<'s>>> {
    let mut table = BTreeMap::new();
    for &name in names {
        let f = m
            .functions
            .iter()
            .find(|f| f.name == name && f.export_abi && f.is_pub)
            .ok_or_else(|| format!("missing public ABI kernel {}.{name}", m.name))?;
        if f.ret_ty != Ty::Scalar(ScalarTy::U64)
            || f.facets.fail_sum.is_some()
            || !f.validated.is_empty()
            || !f.requires.is_empty()
        {
            return Err(format!(
                "storage kernel {name} requires plain u64 result and no entry contracts"
            ));
        }
        let mut params = vec![];
        for id in &f.params {
            let p = &f.locals[id.0 as usize];
            let (kind, edit) = match (p.ty, p.mode) {
                (Ty::Scalar(s), ParamMode::In) => (Kind::Word(bits(s)?), false),
                (Ty::Slice { elem, writable }, mode)
                    if mode
                        == if writable {
                            ParamMode::InOut
                        } else {
                            ParamMode::In
                        } =>
                {
                    (Kind::Slice(bits(elem)?), writable)
                }
                _ => {
                    return Err(format!(
                        "unsupported storage parameter {name}.{} {:?} {:?}",
                        p.name, p.ty, p.mode
                    ));
                }
            };
            params.push(Param {
                name: &p.name,
                kind,
                edit,
            });
        }
        table.insert(
            name,
            Signature {
                params,
                exits: None,
            },
        );
    }
    Ok(table)
}

impl<'s> Context<'_, 's> {
    fn argument(
        &self,
        f: &Frame<'s>,
        a: &Argument<'s>,
        p: &Param<'s>,
        kernel: bool,
    ) -> Result<String> {
        if a.label != p.name || a.edit != p.edit {
            return Err(format!(
                "expected {}{}, got {}{}",
                if p.edit { "edit " } else { "" },
                p.name,
                if a.edit { "edit " } else { "" },
                a.label
            ));
        }
        let root = a.root;
        let c = f.local(root)?;
        if a.edit && !self.param(root)?.edit {
            return Err(format!("cannot edit read-only {root}"));
        }
        let (kind, expr, len) = if let Some(field) = a.field {
            self.slot(root, a.edit)?;
            f.flow.require(root, true)?;
            let n = self.shape.buffers.len();
            if field == self.shape.capacity {
                (Kind::Word(32), format!("(uint32_t){c}[{n}]"), None)
            } else if let Some(i) = self.shape.metadata.iter().position(|&x| x == field) {
                (
                    Kind::Slice(64),
                    format!("({c}+{})", n + 1 + i),
                    Some("1".into()),
                )
            } else if let Some((i, (_, m))) = self
                .shape
                .buffers
                .iter()
                .enumerate()
                .find(|(_, b)| b.0 == field)
            {
                (
                    Kind::Slice(64),
                    format!("(uint64_t *)(uintptr_t){c}[{i}]"),
                    Some(format!("(uint32_t)({m}ULL * {c}[{n}])")),
                )
            } else {
                return Err(format!("unknown storage field {root}.{field}"));
            }
        } else if f.flow.values.contains_key(root) && self.param(root).is_err() {
            (Kind::Word(64), c.into(), None)
        } else {
            let kind = self.param(root)?.kind;
            let len = matches!(kind, Kind::Slice(_)).then(|| format!("{c}n"));
            (kind, c.into(), len)
        };
        if kind != p.kind {
            return Err(format!("expected {:?} at {}, got {kind:?}", p.kind, p.name));
        }
        if let (Kind::Slice(bits), Some(len)) = (kind, len) {
            if kernel {
                let mode = if p.edit { "Mut" } else { "" };
                return Ok(format!("(Laser{mode}SliceU{bits}){{{expr}, {len}}}"));
            }
            return Ok(format!("{expr}, {len}"));
        }
        Ok(expr)
    }

    pub(super) fn call(
        &mut self,
        f: &mut Frame<'s>,
        x: &'s str,
        name: &str,
        args: &[Argument<'s>],
    ) -> Result<()> {
        let sig = self.functions.get(name).ok_or_else(|| {
            format!("expected an imported kernel or earlier boundary function {name}")
        })?;
        if sig.params.len() != args.len() {
            return Err(format!("wrong arity for {name}"));
        }
        let mut inputs = vec![];
        let mut loans: Vec<&Argument<'_>> = vec![];
        let mut actuals = BTreeMap::new();
        for (p, a) in sig.params.iter().zip(args) {
            inputs.push(
                self.argument(f, a, p, sig.exits.is_none())
                    .map_err(|e| format!("{name}: {e}"))?,
            );
            if !matches!(p.kind, Kind::Word(_)) {
                if loans.iter().any(|b| {
                    b.root == a.root
                        && (a.edit
                            || b.edit
                            || p.kind == Kind::Slot
                            || self
                                .param(b.root)
                                .is_ok_and(|x| x.kind == Kind::Slot && b.field.is_none()))
                        && (a.field.is_none() || b.field.is_none() || a.field == b.field)
                }) {
                    return Err(format!(
                        "overlapping edit or whole slot at {name}.{}",
                        p.name
                    ));
                }
                loans.push(a);
            }
            if p.kind == Kind::Slot {
                actuals.insert(p.name, a.root);
            }
        }
        let out = f.bind(x)?;
        f.flow.values.insert(x, Values::All);
        if let Some(exits) = &sig.exits {
            let edges = exits
                .iter()
                .map(|e| e.apply(&f.flow.slots, &actuals))
                .collect();
            f.flow.pending = Some((x, edges));
            writeln!(self.code, "uint64_t {out} = {name}({});", inputs.join(", ")).unwrap();
        } else {
            inputs.push(format!("&{out}"));
            writeln!(
                self.code,
                "uint64_t {out};\nif (laser_{name}({})) __builtin_trap();",
                inputs.join(", ")
            )
            .unwrap();
        }
        Ok(())
    }
}
