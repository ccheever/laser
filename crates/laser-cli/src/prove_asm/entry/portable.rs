//! @ref LLP 0049.019.004#connect-the-portable-loop
//! @ref LLP 0049.019.004#carry-a-prefix-through-an-edit
//! Export the checked K body as data. No source strings, proof scripts,
//! proposed answers or unchecked arithmetic shortcuts cross this boundary.
mod compose;
pub(super) use compose::{program, with_exports};
use laser_ir::{IrFunction, IrModule, IrStmt, PureExpr, ScalarTy, Ty};
use laser_pilot::region::entry::inspect::Plan;
use laser_syntax::{BinOp, ParamMode};

type Result<T> = std::result::Result<T, String>;
const U32: Ty = Ty::Scalar(ScalarTy::U32);
const U64: Ty = Ty::Scalar(ScalarTy::U64);
const BOOL: Ty = Ty::Scalar(ScalarTy::Bool);

// Bound the complete generated program, including nested expressions.
struct Budget {
    remaining: usize,
    fields: bool,
}
impl Budget {
    fn take(&mut self, depth: usize) -> Result<()> {
        if depth > 64 || self.remaining == 0 {
            return Err("portable model exceeds 64 levels or 2048 nodes".into());
        }
        self.remaining -= 1;
        Ok(())
    }

    fn expr(&mut self, x: &PureExpr, depth: usize) -> Result<String> {
        self.take(depth)?;
        Ok(match x {
            PureExpr::Local(i, U32 | U64, _) => format!("(.get {})", i.0),
            // @ref LLP 0049.017.011#checking-the-k-caller
            PureExpr::FieldGet {
                base,
                field_idx,
                ty: U32 | U64,
                ..
            } if self.fields => {
                let PureExpr::Local(id, Ty::Record(_), _) = **base else {
                    return Err("expected a field of a local record".into());
                };
                format!("(.get {})", compose::field(id, *field_idx))
            }
            PureExpr::Int(n, U32, _) if u32::try_from(*n).is_ok() => format!("(.lit {n})"),
            PureExpr::Int(n, U64, _) if u64::try_from(*n).is_ok() => format!("(.lit64 {n})"),
            PureExpr::Cast {
                expr,
                to,
                sign_ext_bits: 0,
                span: _,
            } if matches!(expr.ty(), U32 | U64) && matches!(to, ScalarTy::U32 | ScalarTy::U64) => {
                let op = if *to == ScalarTy::U64 {
                    "widen"
                } else {
                    "narrow"
                };
                format!("(.{op} {})", self.expr(expr, depth + 1)?)
            }
            PureExpr::SliceLen { slice, span: _ } => format!("(.length {})", slice.0),
            PureExpr::Binary {
                op,
                lhs,
                rhs,
                ty: ty @ (U32 | U64),
                unchecked: false,
                site_id: _,
                span: _,
            } => {
                let calc = if *ty == U64 { "calc64" } else { "calc" };
                let name = match op {
                    BinOp::Add => "add",
                    BinOp::Sub => "sub",
                    BinOp::Mul => "mul",
                    BinOp::Div => "div",
                    BinOp::Rem => "rem",
                    BinOp::WrapAdd => "wrapAdd",
                    BinOp::WrapSub => "wrapSub",
                    BinOp::WrapMul => "wrapMul",
                    BinOp::BitAnd => "band",
                    BinOp::BitOr => "bor",
                    BinOp::BitXor => "bxor",
                    BinOp::Shl => "shl",
                    BinOp::Shr => "shr",
                    _ => return Err("portable model needs a word operation".into()),
                };
                format!(
                    "(.{calc} .{name} {} {})",
                    self.expr(lhs, depth + 1)?,
                    self.expr(rhs, depth + 1)?
                )
            }
            _ => return Err("portable model needs u32 or u64 values and u32 views".into()),
        })
    }

    fn test(&mut self, x: &PureExpr, depth: usize) -> Result<String> {
        self.take(depth)?;
        if let PureExpr::Bool(b, _) = x {
            return Ok(format!("(.lit {b})"));
        }
        let PureExpr::Binary {
            op,
            lhs,
            rhs,
            ty: BOOL,
            unchecked: false,
            site_id: _,
            span: _,
        } = x
        else {
            return Err("portable model needs comparisons or boolean connectives".into());
        };
        let name = match op {
            BinOp::And | BinOp::Or => {
                let join = if *op == BinOp::And { "both" } else { "either" };
                return Ok(format!(
                    "(.{join} {} {})",
                    self.test(lhs, depth + 1)?,
                    self.test(rhs, depth + 1)?
                ));
            }
            BinOp::Eq => "eq",
            BinOp::Ne => "ne",
            BinOp::Lt => "lt",
            BinOp::Le => "le",
            BinOp::Gt => "gt",
            BinOp::Ge => "ge",
            _ => return Err("portable model needs word comparisons".into()),
        };
        Ok(format!(
            "(.cmp .{name} {} {})",
            self.expr(lhs, depth + 1)?,
            self.expr(rhs, depth + 1)?
        ))
    }

    fn block(&mut self, body: &[IrStmt], depth: usize) -> Result<String> {
        let mut code = Vec::new();
        for stmt in body {
            self.take(depth)?;
            let d = depth + 1;
            let statement = match stmt {
                IrStmt::Let {
                    dst,
                    value,
                    span: _,
                }
                | IrStmt::Assign {
                    dst,
                    value,
                    span: _,
                } => {
                    format!(".bind {} {}", dst.0, self.expr(value, d)?)
                }
                IrStmt::SliceLoad {
                    dst,
                    slice,
                    index,
                    unchecked: false,
                    site_id: _,
                    span: _,
                } => format!(".load {} {} {}", dst.0, slice.0, self.expr(index, d)?),
                IrStmt::SliceStore {
                    slice,
                    index,
                    value,
                    unchecked: false,
                    site_id: _,
                    span: _,
                } => format!(
                    ".store {} {} {}",
                    slice.0,
                    self.expr(index, d)?,
                    self.expr(value, d)?
                ),
                IrStmt::ForCounted {
                    iv,
                    start,
                    end,
                    invariants,
                    body,
                    span: _,
                } if start.ty() == U32 && end.ty() == U32 => {
                    let inv = invariants
                        .iter()
                        .map(|i| self.test(i, d))
                        .collect::<Result<Vec<_>>>()?;
                    format!(
                        ".counted {} {} {} [{}] {}",
                        iv.0,
                        self.expr(start, d)?,
                        self.expr(end, d)?,
                        inv.join(", "),
                        self.block(body, d)?
                    )
                }
                IrStmt::Break(_) => ".leave".into(),
                IrStmt::If {
                    cond,
                    then_body,
                    else_body,
                    span: _,
                } => format!(
                    ".branch {} {} {}",
                    self.test(cond, d)?,
                    self.block(then_body, d)?,
                    self.block(else_body, d)?
                ),
                IrStmt::While {
                    cond,
                    guard_len: 0,
                    invariants,
                    decreases: None,
                    body,
                    span: _,
                } => {
                    let inv = invariants
                        .iter()
                        .map(|i| self.test(i, d))
                        .collect::<Result<Vec<_>>>()?;
                    format!(
                        ".loop {} [{}] {}",
                        self.test(cond, d)?,
                        inv.join(", "),
                        self.block(body, d)?
                    )
                }
                IrStmt::Return {
                    value: Some(x),
                    span: _,
                } => format!(".finish {}", self.expr(x, d)?),
                _ => {
                    return Err(concat!(
                        "statement outside portable model ",
                        "(while needs a pure guard and no decreases clause)"
                    )
                    .into());
                }
            };
            code.push(statement);
        }
        Ok(format!("[{}]", code.join(",\n ")))
    }
}

// Only the primary procedure is paired with a machine image. Companions
// share its checked module and node budget. They export source data only.
fn definition(budget: &mut Budget, m: &IrModule, name: &str) -> Result<String> {
    laser_pilot::region::entry::inspect::check_source_abi(m, name)?;
    let f = m
        .functions
        .iter()
        .find(|f| f.name == name)
        .ok_or("missing entry")?;
    quote(budget, f)
}

fn parameters(f: &IrFunction) -> Result<String> {
    if f.name.len() > 256 {
        return Err("portable function name exceeds 256 bytes".into());
    }
    let mut params = Vec::new();
    for id in &f.params {
        let p = &f.locals[id.0 as usize];
        let tag = match (p.ty, p.mode) {
            (U32, ParamMode::In) => "scalar",
            (U64, ParamMode::In) => "long",
            (
                Ty::Slice {
                    elem: ScalarTy::U32,
                    writable: false,
                },
                ParamMode::In,
            ) => "view",
            (
                Ty::Slice {
                    elem: ScalarTy::U32,
                    writable: true,
                },
                ParamMode::InOut,
            ) => "edit",
            _ => return Err("unsupported portable parameter".into()),
        };
        params.push(format!(".{tag} {}", id.0));
    }
    Ok(params.join(", "))
}

fn quote(budget: &mut Budget, f: &IrFunction) -> Result<String> {
    let params = parameters(f)?;
    let name = &f.name;
    let body = budget.block(&f.body, 0)?;
    // @ref LLP 0049.019.004#name-facts-in-the-source — retain all
    // same-spelled declarations. Never truncate an oversized name.
    // It has no lookup entry, but the statement and slot still execute.
    let mut bindings = Vec::new();
    for local in f
        .locals
        .iter()
        .filter(|l| !l.is_temp && !l.field_snapshot && l.name.len() <= 256)
    {
        bindings.push(format!("({:?}, {})", local.name.as_bytes(), local.id.0));
    }
    Ok(format!(
        "⟨{:?}, [{}], {}, [{}],\n {}⟩",
        name.as_bytes(),
        params,
        f.ret_ty == U64,
        bindings.join(", "),
        body
    ))
}

// @ref LLP 0049.019.005#first-eligible-visit — optional search hints.
// Serialize names as data. Never splice identifiers into a Lean term.
pub(super) fn label_data(plan: &Plan<'_>) -> Result<String> {
    let names = plan.named_labels();
    if names.len() > 4096 {
        return Err("proof input exceeds 4096 named labels".into());
    }
    let mut budget = 65536usize;
    let mut entries = Vec::with_capacity(names.len());
    for (name, pc) in names {
        if name.len() > 256 {
            return Err("proof label exceeds 256 bytes".into());
        }
        budget = budget
            .checked_sub(name.len())
            .ok_or("proof label names exceed 64 KiB")?;
        entries.push(format!("({:?}, {pc})", name.as_bytes()));
    }
    // A single large literal (even with inline nested lists) can hit
    // Lean's recursion limit. Give each small group its own declaration.
    use std::fmt::Write as _;
    let mut out = String::new();
    let ty = "List (List Nat × Nat)";
    let data = if entries.len() <= 64 {
        format!("[{}]", entries.join(", "))
    } else {
        let mut groups = Vec::new();
        for (id, chunk) in entries.chunks(64).enumerate() {
            let key = format!("labelGroup{id}");
            writeln!(out, "private def {key} : {ty} := [{}]", chunk.join(", ")).unwrap();
            groups.push(key);
        }
        format!("List.flatten [{}]", groups.join(", "))
    };
    writeln!(out, "def machineLabels : {ty} := {data}").unwrap();
    Ok(out)
}

pub(super) fn input(
    m: &IrModule,
    plan: &Plan<'_>,
    companions: &[&str],
    with_labels: bool,
) -> Result<String> {
    use std::fmt::Write as _;
    let mut budget = Budget {
        remaining: 2048,
        fields: false,
    };
    let primary = definition(&mut budget, m, plan.name())?;
    let (gpr, simd, flags) = plan.declared_frame();
    let mut out = format!(
        concat!(
            "{}\nnamespace Laser.Portable\n",
            "def primary : Definition := {}\n",
            "def params := primary.params\ndef program := primary.body\n",
            "theorem slots : output params < 8 := by decide +kernel\n",
            "def gpr : List Nat := {:?}\ndef simd : List Nat := {:?}\n",
            "def nzcv : Bool := {}\n"
        ),
        include_str!("portable.lean"),
        primary,
        gpr,
        simd,
        flags
    );
    for (index, &name) in companions.iter().enumerate() {
        if name == plan.name() {
            return Err("primary cannot also be a companion".into());
        }
        let data = definition(&mut budget, m, name)?;
        writeln!(out, "def other{index} : Definition := {data}").unwrap();
        writeln!(
            out,
            "theorem slots{index} : output other{index}.params < 8 := by decide +kernel"
        )
        .unwrap();
    }
    let names = (0..companions.len())
        .map(|i| format!("other{i}"))
        .collect::<Vec<_>>()
        .join(", ");
    writeln!(out, "def companions : List Definition := [{names}]").unwrap();
    if with_labels {
        out.push_str(&label_data(plan)?);
    }
    out.push_str("end Laser.Portable\n");
    Ok(out)
}

#[test]
fn proof_label_limits_count_aliases_and_never_truncate() {
    let emit = |count: usize, width: usize| {
        let mut text = String::from("machine arm64 f abi align 4:\n\tclobber x0\n\tentry:\n");
        for n in 0..count {
            let name = format!("p{n:04}");
            text.push_str(&format!("\t{name:a<width$}:\n"));
        }
        text.push_str("\t\tret\n");
        label_data(&Plan::parse(&text).unwrap())
    };
    assert!(emit(1, 256).is_ok());
    assert!(emit(1, 257).unwrap_err().contains("256 bytes"));
    assert!(emit(255, 256).is_ok());
    assert!(emit(256, 256).unwrap_err().contains("64 KiB"));
    let full = emit(4095, 5).unwrap();
    assert_eq!(full.matches("private def labelGroup").count(), 64);
    assert!(full.contains("List.flatten [labelGroup0, labelGroup1,"));
    assert!(full.contains(", labelGroup63]"));
    assert!(emit(4096, 5).unwrap_err().contains("4096 named labels"));
}
