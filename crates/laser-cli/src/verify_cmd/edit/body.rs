//! @ref LLP 0049.017.010.001#typed-edit-equations
//! Emit combinators of Laser.Edit.K, once per body. Open parameters are
//! numbered by static occurrence, with explicit substitution at closure.
use super::*;
use laser_ir::{ConstVal, IrStmt as S, PureExpr as E};
use laser_syntax::BinOp as B;
use std::collections::BTreeMap;

struct Body<'a> {
    module: &'a IrModule,
    f: &'a IrFunction,
    earlier: &'a [Target<'a>],
    id: usize,
    sites: Vec<(String, usize)>,
    tables: BTreeMap<LocalId, String>,
    prefix: String,
    loops: Vec<String>,
    left: usize,
}

impl Body<'_> {
    fn ty(&self, id: LocalId) -> Ty {
        self.f.locals[id.0 as usize].ty
    }

    fn take(&mut self, depth: usize) -> Result<()> {
        if depth > 64 || self.left == 0 {
            return Err("edit input exceeds 64 levels or 4096 nodes".into());
        }
        self.left -= 1;
        Ok(())
    }

    fn slots(&self, id: LocalId) -> Result<Vec<String>> {
        let t = self.ty(id);
        if let Ty::Record(r) = t {
            shape(self.module, t)?;
            Ok((0..self.module.record(r).fields.len())
                .map(|j| format!("(field {} {j})", id.0))
                .collect())
        } else {
            bits(t)?;
            Ok(vec![id.0.to_string()])
        }
    }

    fn expr(&mut self, e: &E, d: usize) -> Result<String> {
        self.take(d)?;
        Ok(match e {
            E::Int(n, t, _) if *n >= 0 && *n < (1i128 << bits(*t)?) => format!("(K.lit {n})"),
            E::Byte(n, _) => format!("(K.lit {n})"),
            E::Local(i, t, _) if self.ty(*i) == *t && bits(*t).is_ok() => {
                format!("(K.get {})", i.0)
            }
            E::SliceLen { slice, .. } if self.f.params.contains(slice) => {
                format!("(K.len {})", slice.0)
            }
            E::FieldGet {
                base,
                record,
                field_idx,
                ty,
                ..
            } => {
                let E::Local(id, Ty::Record(r), _) = base.as_ref() else {
                    return Err("expected local record".into());
                };
                if r != record
                    || self.ty(*id) != base.ty()
                    || self
                        .module
                        .record(*r)
                        .fields
                        .get(*field_idx as usize)
                        .is_none_or(|f| f.ty != *ty)
                {
                    return Err("field does not match product".into());
                }
                let slots = self.slots(*id)?;
                format!("(K.get {})", slots[*field_idx as usize])
            }
            E::Cast {
                expr,
                sign_ext_bits: 0,
                ..
            } if bits(expr.ty())? <= bits(e.ty())? => self.expr(expr, d + 1)?,
            E::Binary {
                op,
                lhs,
                rhs,
                ty: U32,
                ..
            } if lhs.ty() == U32 && rhs.ty() == U32 => {
                let name = match op {
                    B::Add => "K.add",
                    B::Sub => "K.sub",
                    B::Mul => "K.mul",
                    B::WrapAdd => "K.plus",
                    B::WrapSub => "K.minus",
                    B::BitAnd => "K.mask",
                    B::Shl => "shl",
                    B::Shr => "K.shr",
                    _ => return Err("unsupported word operation".into()),
                };
                format!(
                    "({name} {} {})",
                    self.expr(lhs, d + 1)?,
                    self.expr(rhs, d + 1)?
                )
            }
            _ => return Err("unsupported edit expression".into()),
        })
    }

    fn pred(&mut self, e: &E, d: usize) -> Result<String> {
        self.take(d)?;
        let E::Binary {
            op,
            lhs,
            rhs,
            ty: BOOL,
            ..
        } = e
        else {
            return Err("expected comparison".into());
        };
        if matches!(op, B::And | B::Or) {
            return Ok(format!(
                "(K.{} {} {})",
                if *op == B::And { "conj" } else { "disj" },
                self.pred(lhs, d + 1)?,
                self.pred(rhs, d + 1)?
            ));
        }
        if lhs.ty() != rhs.ty() {
            return Err("comparison changes width".into());
        }
        let (op, a, b) = match op {
            B::Eq => ("eq", lhs, rhs),
            B::Ne => ("ne", lhs, rhs),
            B::Lt => ("lt", lhs, rhs),
            B::Le => ("le", lhs, rhs),
            B::Gt => ("lt", rhs, lhs),
            B::Ge => ("le", rhs, lhs),
            _ => return Err("unsupported edit predicate".into()),
        };
        Ok(format!(
            "(K.{op} {} {})",
            self.expr(a, d + 1)?,
            self.expr(b, d + 1)?
        ))
    }

    fn values(&mut self, e: &E, depth: usize) -> Result<String> {
        let xs = match e {
            E::RecordLit { record, fields, .. } => {
                shape(self.module, e.ty())?;
                let r = self.module.record(*record);
                if r.fields.len() != fields.len()
                    || r.fields.iter().zip(fields).any(|(a, b)| a.ty != b.ty())
                {
                    return Err("product constructor types differ".into());
                }
                fields
                    .iter()
                    .map(|x| self.expr(x, depth + 1))
                    .collect::<Result<Vec<_>>>()?
            }
            E::Local(i, Ty::Record(_), _) if self.ty(*i) == e.ty() => self
                .slots(*i)?
                .iter()
                .map(|x| format!("K.get {x}"))
                .collect(),
            _ => vec![self.expr(e, depth + 1)?],
        };
        Ok(format!("[{}]", xs.join(", ")))
    }

    fn call(&mut self, dst: LocalId, name: &str, args: &[(ParamMode, E)]) -> Result<String> {
        let key = name
            .strip_prefix("__modcall_")
            .ok_or("expected imported function")?;
        let mut matches = self
            .module
            .imported_fns
            .iter()
            .filter(|imp| imp.name == key);
        let imp = matches.next().ok_or("unknown import")?;
        if matches.next().is_some()
            || self.ty(dst) != imp.ret_ty
            || !imp.requires.is_empty()
            || !imp.ensures.is_empty()
        {
            return Err("ambiguous or unsupported import".into());
        }
        let (j, _) = self
            .earlier
            .iter()
            .enumerate()
            .find(|(_, (m, f))| {
                m.imported_target(imp)
                    .or_else(|| m.imported_scalar_product(self.module, imp))
                    .is_some_and(|g| std::ptr::eq(*f, g))
            })
            .ok_or_else(|| {
                format!(
                    "list resolved provider {}.{} before its client",
                    imp.module, imp.name
                )
            })?;
        if args.len() != imp.params.len() {
            return Err("wrong arity".into());
        }
        let mut ids = vec![];
        for ((how, e), (_, mode, ty, _)) in args.iter().zip(&imp.params) {
            let E::Local(i, t, _) = e else {
                return Err("expected view parameter".into());
            };
            if how != mode || t != ty || !self.f.params.contains(i) || self.ty(*i) != *ty {
                return Err("incompatible edit argument or mode".into());
            }
            ids.push(i.0);
        }
        let n = self.sites.len();
        let site = format!("site{}_{}", self.id, n);
        writeln!(
            self.prefix,
            "def {site} : Site := ⟨name{j}, {n}, {}, {ids:?}⟩",
            dst.0
        )
        .unwrap();
        self.sites.push((site.clone(), j));
        Ok(format!(
            "invoke _bytes _call{n} {site} [{}]",
            self.slots(dst)?.join(", ")
        ))
    }

    fn block(&mut self, ss: &[S], depth: usize, in_loop: bool) -> Result<String> {
        // ROM reads resolve only through declarations visible here.
        // Declarations in a branch or loop end with that body.
        let outer = self.tables.clone();
        let mut terms = vec![];
        for s in ss {
            self.take(depth)?;
            let term = match s {
                S::Let {
                    dst,
                    value:
                        E::RomRef {
                            defining_mod,
                            name,
                            len,
                            is_extern: false,
                            ..
                        },
                    ..
                } if self.ty(*dst) == BYTES && defining_mod == &self.module.name => {
                    let c = self
                        .module
                        .consts
                        .iter()
                        .find(|c| &c.name == name)
                        .ok_or("missing ROM")?;
                    let ConstVal::RomBytes(data) = &c.value else {
                        return Err("expected ROM bytes".into());
                    };
                    if data.len() != *len as usize || data.len() > 65536 || c.ty != BYTES {
                        return Err("invalid or excessive ROM".into());
                    }
                    let table = format!("table{}_{}", self.id, dst.0);
                    writeln!(self.prefix, "def {table} : Array Nat := ({data:?}).toArray").unwrap();
                    if self.tables.insert(*dst, table).is_some() {
                        return Err("duplicate ROM slot".into());
                    }
                    continue;
                }
                S::Let { dst, value, .. } | S::Assign { dst, value, .. }
                    if self.ty(*dst) == value.ty() =>
                {
                    if matches!(value.ty(), Ty::Record(_)) {
                        format!(
                            "assign [{}] {}",
                            self.slots(*dst)?.join(", "),
                            self.values(value, depth)?
                        )
                    } else {
                        format!("wordOp (K.set {} {})", dst.0, self.expr(value, depth + 1)?)
                    }
                }
                S::If {
                    cond,
                    then_body,
                    else_body,
                    ..
                } => format!(
                    "branch {} {} {}",
                    self.pred(cond, depth + 1)?,
                    self.block(then_body, depth + 1, in_loop)?,
                    self.block(else_body, depth + 1, in_loop)?
                ),
                S::ForCounted {
                    iv,
                    start,
                    end,
                    invariants,
                    body,
                    ..
                } if invariants.is_empty()
                    && self.ty(*iv) == U32
                    && start.ty() == U32
                    && end.ty() == U32 =>
                {
                    let inner = self.block(body, depth + 1, true)?;
                    let arg = (0..self.sites.len())
                        .map(|i| format!(" _call{i}"))
                        .collect::<String>();
                    let name = format!("step{}_{}", self.id, self.loops.len());
                    self.loops.push(format!(
                        "def {name} (_bytes : Bytes){} : Op := K.Product.seq {inner}",
                        binders(self.sites.len())
                    ));
                    format!(
                        "counted {} {} {} ({name} _bytes{arg})",
                        iv.0,
                        self.expr(start, depth + 1)?,
                        self.expr(end, depth + 1)?
                    )
                }
                S::Break(_) if in_loop => "leave".into(),
                S::SliceLoad {
                    dst, slice, index, ..
                } if index.ty() == U32 => {
                    let idx = self.expr(index, depth + 1)?;
                    match (self.ty(*slice), self.ty(*dst)) {
                        (WORDS, U32) if self.f.params.contains(slice) => {
                            format!("load {} {} {idx}", dst.0, slice.0)
                        }
                        (BYTES, Ty::Scalar(ScalarTy::U8)) => {
                            let source = if self.f.params.contains(slice) {
                                format!("byte _bytes {}", slice.0)
                            } else {
                                format!("rom {}", self.tables.get(slice).ok_or("unbound ROM")?)
                            };
                            format!("wordOp (K.set {} ({source} {idx}))", dst.0)
                        }
                        _ => return Err("unsupported load".into()),
                    }
                }
                S::SliceReadLe {
                    dst,
                    slice,
                    index,
                    width: 2,
                    signed: false,
                    ..
                } if self.ty(*dst) == U32 && index.ty() == U32 => {
                    let i = self.expr(index, depth + 1)?;
                    let table = self
                        .tables
                        .get(slice)
                        .ok_or("expected local ROM for read_u16_le")?;
                    format!("wordOp (K.set {} (half {table} {i}))", dst.0)
                }
                S::SliceStore {
                    slice,
                    index,
                    value,
                    ..
                } if self.f.params.contains(slice)
                    && self.ty(*slice) == WORDS
                    && index.ty() == U32
                    && value.ty() == U32 =>
                {
                    format!(
                        "store {} {} {}",
                        slice.0,
                        self.expr(index, depth + 1)?,
                        self.expr(value, depth + 1)?
                    )
                }
                S::BuiltinCall {
                    dst: Some(dst),
                    name,
                    args,
                    on_err_drops,
                    ..
                } if on_err_drops.is_empty() => self.call(*dst, name, args)?,
                S::Return {
                    value: Some(value), ..
                } if value.ty() == self.f.ret_ty => {
                    format!("finish {}", self.values(value, depth)?)
                }
                _ => return Err("unsupported edit statement, invariant, or call".into()),
            };
            terms.push(term)
        }
        self.tables = outer;
        Ok(format!("[{}]", terms.join(",\n    ")))
    }
}

fn binders(n: usize) -> String {
    (0..n).map(|i| format!(" (_call{i} : Service)")).collect()
}

pub(super) fn emit(
    out: &mut String,
    id: usize,
    (module, f): Target<'_>,
    earlier: &[Target<'_>],
) -> Result<()> {
    let mut b = Body {
        module,
        f,
        earlier,
        id,
        sites: vec![],
        tables: BTreeMap::new(),
        prefix: String::new(),
        loops: vec![],
        left: 4096,
    };
    let terms = b.block(&f.body, 0, false)?;
    out.push_str(&b.prefix);
    for step in &b.loops {
        writeln!(out, "{step}").unwrap();
    }
    let links = b
        .sites
        .iter()
        .map(|(_, j)| format!(" closed{j}"))
        .collect::<String>();
    writeln!(
        out,
        "def open{id}{} : Service := fun _bytes => K.Product.run (K.Product.seq {terms})",
        binders(b.sites.len())
    )
    .unwrap();
    writeln!(out, "def closed{id} : Service := open{id}{links}").unwrap();
    Ok(())
}
