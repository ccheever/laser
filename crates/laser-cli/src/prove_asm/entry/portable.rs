//! @ref LLP 0049.019.004#connect-the-portable-loop
//! Export the checked K body as data. No source strings, proof scripts,
//! proposed answers or unchecked arithmetic shortcuts cross this boundary.
use laser_ir::{IrModule, IrStmt, PureExpr, ScalarTy, Ty};
use laser_pilot::region::entry::inspect::Plan;
use laser_syntax::{BinOp, ParamMode};

type Result<T> = std::result::Result<T, String>;
const U32: Ty = Ty::Scalar(ScalarTy::U32);
const BOOL: Ty = Ty::Scalar(ScalarTy::Bool);

// Bound the complete generated program, including nested expressions.
struct Budget(usize);
impl Budget {
    fn take(&mut self, depth: usize) -> Result<()> {
        if depth > 64 || self.0 == 0 {
            return Err("portable model exceeds 64 levels or 2048 nodes".into());
        }
        self.0 -= 1;
        Ok(())
    }

    fn expr(&mut self, x: &PureExpr, depth: usize) -> Result<String> {
        self.take(depth)?;
        Ok(match x {
            PureExpr::Local(i, U32, _) => format!("(.get {})", i.0),
            PureExpr::Int(n, U32, _) if u32::try_from(*n).is_ok() => format!("(.lit {n})"),
            PureExpr::SliceLen { slice, span: _ } => format!("(.length {})", slice.0),
            PureExpr::Binary {
                op,
                lhs,
                rhs,
                ty: U32,
                unchecked: false,
                site_id: _,
                span: _,
            } => {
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
                    _ => return Err("portable model needs a u32 operation".into()),
                };
                format!(
                    "(.calc .{name} {} {})",
                    self.expr(lhs, depth + 1)?,
                    self.expr(rhs, depth + 1)?
                )
            }
            _ => return Err("portable model needs u32 values and immutable u32 views".into()),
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
            _ => return Err("portable model needs u32 comparisons".into()),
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
                        "statement outside read-only portable model ",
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

// Plan::obligations has checked the named function, public ABI, effects
// (including output in x0..x7) and absence of contracts. Unrelated
// functions are never interpreted. Require the pre-elision IR here.
pub(super) fn input(m: &IrModule, plan: &Plan<'_>) -> Result<String> {
    let f = m
        .functions
        .iter()
        .find(|f| f.name == plan.name())
        .ok_or("missing entry")?;
    if f.ret_ty != U32 {
        return Err("portable model needs a u32 result".into());
    }
    let mut params = Vec::new();
    for id in &f.params {
        let p = &f.locals[id.0 as usize];
        let tag = match (p.ty, p.mode) {
            (U32, ParamMode::In) => "scalar",
            (
                Ty::Slice {
                    elem: ScalarTy::U32,
                    writable: false,
                },
                ParamMode::In,
            ) => "view",
            _ => return Err("portable model needs u32 or immutable Slice[u32] parameters".into()),
        };
        params.push(format!(".{tag} {}", id.0));
    }
    let body = Budget(2048).block(&f.body, 0)?;
    let (gpr, simd, flags) = plan.declared_frame();
    Ok(format!(
        concat!(
            "{}\nnamespace Laser.Portable\n",
            "def params : List Param := [{}]\n",
            "theorem slots : output params < 8 := by decide +kernel\n",
            "def program : List Stmt :=\n {}\n",
            "def gpr : List Nat := {:?}\ndef simd : List Nat := {:?}\n",
            "def nzcv : Bool := {}\nend Laser.Portable\n"
        ),
        include_str!("portable.lean"),
        params.join(", "),
        body,
        gpr,
        simd,
        flags
    ))
}
