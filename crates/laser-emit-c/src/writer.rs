//! @ref LLP 0046.040.002.002#reviewed-design — exact typed form for
//! a validator with one independent transition per input column. The
//! original K loop remains executable as a separate reference.

use crate::is_valid_symbol_prefix;
use laser_ir::{IrFunction, IrStmt as Stmt, LocalId, PureExpr as Expr, ScalarTy, Ty};
use laser_syntax::BinOp;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

type Id = LocalId;
type Check<T> = Result<T, &'static str>;

struct Column {
    slot: Id,
    cursor: Id,
    width: u32,
    body: String,
}

#[derive(Clone, Copy)]
enum Binding {
    Length(usize),
    Initial(u32),
    State(usize),
    Cursor(usize),
}

#[derive(Default)]
struct Plan {
    // Maps use resolved slots, including in the presence of shadowing.
    inputs: BTreeMap<Id, usize>,
    env: BTreeMap<Id, Binding>,
    fixed: BTreeSet<usize>,
    initial: BTreeMap<Id, u32>,
    columns: Vec<Column>,
    finish: String,
}

fn binary(x: &Expr, want: BinOp) -> Option<(&Expr, &Expr)> {
    match x {
        Expr::Binary { op, lhs, rhs, .. } if *op == want => Some((lhs, rhs)),
        _ => None,
    }
}
fn word(x: &Expr) -> Option<u32> {
    match x {
        Expr::Int(n, Ty::Scalar(ScalarTy::U32), _) => u32::try_from(*n).ok(),
        _ => None,
    }
}
fn local(x: &Expr) -> Option<Id> {
    if let Expr::Local(id, _, _) = x {
        Some(*id)
    } else {
        None
    }
}

fn rejection(st: &Stmt) -> Check<&Expr> {
    if let Stmt::If {
        cond,
        then_body,
        else_body,
        ..
    } = st
        && else_body.is_empty()
        && matches!(
            then_body.as_slice(),
            [Stmt::Return {
                value: Some(Expr::Bool(false, _)),
                ..
            }]
        )
    {
        return Ok(cond);
    }
    Err("expected if condition: return false")
}

impl Plan {
    fn length(&self, x: &Expr) -> Option<usize> {
        match x {
            Expr::SliceLen { slice, .. } => self.inputs.get(slice).copied(),
            Expr::Local(id, ..) => match self.env.get(id) {
                Some(Binding::Length(n)) => Some(*n),
                _ => None,
            },
            _ => None,
        }
    }

    fn init(&mut self, dst: Id, value: &Expr) -> Check<()> {
        let binding = if let Some(n) = self.length(value) {
            Binding::Length(n)
        } else {
            Binding::Initial(word(value).ok_or("initialize state with u32 constants or lengths")?)
        };
        if self.env.insert(dst, binding).is_some() {
            return Err("duplicate scalar initialization");
        }
        Ok(())
    }

    fn transition(
        &mut self,
        f: &IrFunction,
        cond: &Expr,
        invariants: &[Expr],
        body: &[Stmt],
    ) -> Check<()> {
        let j = self.columns.len();
        let Some(&slot) = f.params.get(j) else {
            return Err("extra column loop");
        };
        let bad = "expected while column.len - cursor >= stride in parameter order";
        let (sub, w) = binary(cond, BinOp::Ge).ok_or(bad)?;
        let (len, pos) = binary(sub, BinOp::Sub).ok_or(bad)?;
        let width = word(w).filter(|v| (1..=64).contains(v)).ok_or(bad)?;
        let cursor = local(pos).ok_or(bad)?;
        if self.length(len) != Some(j) {
            return Err(bad);
        }
        if !matches!(self.env.get(&cursor), Some(Binding::Initial(0))) {
            return Err("expected a fresh zero cursor for each column");
        }
        for inv in invariants {
            let why = "only cursor <= column.len is implied by the transition";
            let (a, b) = binary(inv, BinOp::Le).ok_or(why)?;
            if local(a) != Some(cursor) || self.length(b) != Some(j) {
                return Err(why);
            }
        }
        let tail = "last statement must advance cursor by exactly the record width";
        let Some((Stmt::Assign { dst, value, .. }, step)) = body.split_last() else {
            return Err(tail);
        };
        let (a, b) = binary(value, BinOp::Add)
            .or_else(|| binary(value, BinOp::WrapAdd))
            .ok_or(tail)?;
        if *dst != cursor || local(a) != Some(cursor) || word(b) != Some(width) {
            return Err(tail);
        }
        self.env.insert(cursor, Binding::Cursor(j));
        self.columns.push(Column {
            slot,
            cursor,
            width,
            body: String::new(),
        });
        let mut context = Context {
            plan: self,
            column: Some(j),
            locals: BTreeSet::new(),
        };
        let mut code = String::new();
        for s in step {
            context.statement(s, j, &mut code)?;
        }
        self.columns[j].body = code;
        Ok(())
    }

    fn terminal(&mut self, x: &Expr) -> Check<String> {
        Context {
            plan: self,
            column: None,
            locals: BTreeSet::new(),
        }
        .expr(x)
    }

    fn parse(f: &IrFunction) -> Check<Self> {
        let mut p = Plan::default();
        for (j, &slot) in f.params.iter().enumerate() {
            let l = &f.locals[slot.0 as usize];
            if !is_valid_symbol_prefix(&l.name) {
                return Err("invalid input name");
            }
            p.inputs.insert(slot, j);
        }
        let Some((
            Stmt::Return {
                value: Some(result),
                ..
            },
            code,
        )) = f.body.split_last()
        else {
            return Err("expected a final acceptance test");
        };
        for s in code {
            match s {
                Stmt::Let { dst, value, .. } => p.init(*dst, value)?,
                Stmt::While {
                    cond,
                    guard_len: 0,
                    invariants,
                    decreases: None,
                    body,
                    ..
                } => {
                    p.transition(f, cond, invariants, body)?;
                }
                Stmt::While { .. } => {
                    return Err("expected a direct loop condition and no decreases clause");
                }
                _ => {
                    let guard = p.terminal(rejection(s)?)?;
                    writeln!(p.finish, "if {guard} {{ return None; }}").unwrap();
                }
            }
        }
        if p.columns.len() != f.params.len() {
            return Err("expected one loop per input");
        }
        let ok = p.terminal(result)?;
        writeln!(p.finish, "if !({ok}) {{ return None; }}").unwrap();
        Ok(p)
    }
}

struct Context<'a> {
    plan: &'a mut Plan,
    column: Option<usize>,
    locals: BTreeSet<Id>,
}

impl Context<'_> {
    fn read(&mut self, id: Id) -> Check<String> {
        let v = format!("v{}", id.0);
        if self.locals.contains(&id) {
            return Ok(v);
        }
        let Some(&b) = self.plan.env.get(&id) else {
            return Err("read outside the current transition");
        };
        match (self.column, b) {
            // Deferred guards preceding a loop see the initializer. Later
            // guards see the committed state, which no other loop can edit.
            (None, Binding::Initial(n)) => Ok(format!("{n}u32")),
            (None, Binding::State(_)) => Ok(format!("self.s{}", id.0)),
            (None, Binding::Cursor(j)) => Ok(format!("n{j}")),
            (Some(j), Binding::Initial(n)) => {
                self.plan.env.insert(id, Binding::State(j));
                self.plan.initial.insert(id, n);
                Ok(v)
            }
            (Some(j), Binding::State(k) | Binding::Cursor(k)) if j == k => Ok(v),
            _ => Err("transition depends on another column's state"),
        }
    }

    // Only total unsigned comparisons, logic and bit operations can be
    // moved. All arithmetic on the cursor is checked structurally.
    fn expr(&mut self, x: &Expr) -> Check<String> {
        if let Some(j) = self.plan.length(x) {
            return if self.column.is_some() {
                self.plan.fixed.insert(j);
                Ok(format!("self.n{j}"))
            } else {
                Ok(format!("n{j}"))
            };
        }
        match x {
            Expr::Bool(v, _) => Ok(v.to_string()),
            Expr::Int(n, Ty::Scalar(t), _) => match t {
                ScalarTy::U8 if u8::try_from(*n).is_ok() => Ok(format!("{n}u8")),
                ScalarTy::U32 if u32::try_from(*n).is_ok() => Ok(format!("{n}u32")),
                ScalarTy::U64 if u64::try_from(*n).is_ok() => Ok(format!("{n}u64")),
                _ => Err("expected unsigned literal"),
            },
            Expr::Local(id, ..) => self.read(*id),
            Expr::Unary {
                op: laser_syntax::UnaryOp::Not,
                expr,
                ty: Ty::Scalar(ScalarTy::Bool),
                ..
            } => Ok(format!("(!{})", self.expr(expr)?)),
            Expr::Binary { op, lhs, rhs, .. } => {
                use BinOp::*;
                let symbol = match op {
                    Eq => "==",
                    Ne => "!=",
                    Lt => "<",
                    Gt => ">",
                    Le => "<=",
                    Ge => ">=",
                    And => "&&",
                    Or => "||",
                    BitAnd => "&",
                    BitOr => "|",
                    BitXor => "^",
                    _ => return Err("expected total comparison, bit or logical operation"),
                };
                Ok(format!(
                    "({} {symbol} {})",
                    self.expr(lhs)?,
                    self.expr(rhs)?
                ))
            }
            _ => Err("unsupported transition expression"),
        }
    }

    fn statement(&mut self, s: &Stmt, j: usize, out: &mut String) -> Check<()> {
        match s {
            Stmt::SliceLoad {
                dst, slice, index, ..
            } => {
                let col = &self.plan.columns[j];
                let bad = "load must be within this record at cursor plus a constant";
                let offset = if local(index) == Some(col.cursor) {
                    0
                } else {
                    let (a, b) = binary(index, BinOp::Add).ok_or(bad)?;
                    if local(a) != Some(col.cursor) {
                        return Err(bad);
                    }
                    word(b).ok_or(bad)?
                };
                if *slice != col.slot || offset >= col.width {
                    return Err(bad);
                }
                self.locals.insert(*dst);
                writeln!(out, "let v{}=record[{offset}];", dst.0).unwrap();
            }
            Stmt::Let { dst, value, .. } => {
                let v = self.expr(value)?;
                self.locals.insert(*dst);
                writeln!(out, "let v{}={v};", dst.0).unwrap();
            }
            Stmt::Assign { dst, value, .. } => {
                let v = self.expr(value)?;
                self.read(*dst)?;
                if !matches!(self.plan.env.get(dst),Some(Binding::State(k)) if *k==j) {
                    return Err("only state owned by this transition can change");
                }
                writeln!(out, "v{}={v};", dst.0).unwrap();
            }
            _ => {
                let guard = self.expr(rejection(s)?)?;
                writeln!(out, "if {guard} {{ return Err(WriterError::Invalid); }}").unwrap();
            }
        }
        Ok(())
    }
}

impl Plan {
    fn emit(&self, f: &IrFunction) -> Check<String> {
        if f.params.is_empty() || !f.requires.is_empty() || !f.ensures.is_empty() {
            return Err("writer requires a nonempty input list and no validator contracts");
        }
        let mut fields = Vec::new();
        let mut args = Vec::new();
        let mut init = Vec::new();
        let mut checks = String::new();
        let mut methods = String::new();
        let mut lengths = String::new();
        let mut views = Vec::new();
        for (j, c) in self.columns.iter().enumerate() {
            let l = &f.locals[c.slot.0 as usize];
            let name = &l.name;
            let Ty::Slice {
                elem,
                writable: false,
            } = l.ty
            else {
                return Err("expected immutable slice");
            };
            let ty = match elem {
                ScalarTy::U8 => "u8",
                ScalarTy::U32 => "u32",
                ScalarTy::U64 => "u64",
                _ => return Err("expected unsigned column"),
            };
            let w = c.width;
            let col = format!("c{j}");
            let param = format!("{col}: &'a mut ::std::vec::Vec<[{ty};{w}]>");
            fields.push(param.clone());
            args.push(param);
            init.push(col.clone());
            writeln!(checks, "if !{col}.is_empty() {{return None;}}").unwrap();
            writeln!(lengths, "let n{j}=(self.{col}.len()*{w}) as u32;").unwrap();
            views.push(format!("v{j}:self.{col}.as_flattened()"));
            // Every committed length is a representable word count, even
            // when a growable input has no prescribed final size.
            let mut limit = format!("(u32::MAX as usize)/{w}");
            if self.fixed.contains(&j) {
                limit = format!("(self.n{j} as usize)/{w}");
                fields.push(format!("n{j}:u32"));
                args.push(format!("records_{name}:usize"));
                init.push(format!("n{j}"));
                writeln!(
                    checks,
                    "let n{j}=u32::try_from(records_{name}).ok()?.checked_mul({w})?;"
                )
                .unwrap();
                writeln!(lengths, "if self.n{j}!=n{j} {{return None;}}").unwrap();
            }
            let mut begin = String::new();
            let mut commit = String::new();
            for (&id, n) in &self.initial {
                if matches!(self.env[&id], Binding::State(k) if k==j) {
                    let i = id.0;
                    fields.push(format!("s{i}:u32"));
                    init.push(format!("s{i}:{n}"));
                    writeln!(begin, "let mut v{i}=self.s{i};").unwrap();
                    writeln!(commit, "self.s{i}=v{i};").unwrap();
                }
            }
            let iv = c.cursor.0;
            let body = &c.body;
            writeln!(
                methods,
                "\
#[inline]
pub fn len_{name}(&self)->usize {{ self.{col}.len() }}
#[inline]
#[must_use]
pub fn reserve_{name}(&mut self, more:usize)->bool {{
    more <= ({limit})-self.{col}.len() && self.{col}.try_reserve(more).is_ok()
}}
#[inline(always)]
pub fn push_{name}(&mut self,record:[{ty};{w}])->Result<(),WriterError> {{
    if self.{col}.len() >= {limit} {{return Err(WriterError::Length);}}
    if self.{col}.len()==self.{col}.capacity() {{return Err(WriterError::Full);}}
    let v{iv}=(self.{col}.len()*{w}) as u32;
    {begin}{body}
    self.{col}.push(record);
    {commit}
    Ok(())
}}"
            )
            .unwrap();
        }
        Ok(format!(
            "\
#[derive(Debug,PartialEq,Eq)]
pub enum WriterError {{ Full, Length, Invalid }}
/// Failed pushes retain the committed prefix. Only reserve can grow a column.
#[must_use]
pub struct CheckedWriter<'a> {{ {} }}
#[allow(unused_parens, unused_variables, unused_mut, unused_assignments)]
impl<'a> CheckedWriter<'a> {{
    #[inline]
    pub fn new({})->Option<Self> {{
        {checks}
        Some(Self{{ {} }})
    }}
    {methods}
    #[inline]
    pub fn finish(self)->Option<CheckedView<'a>> {{
        {lengths}{}
        Some(CheckedView{{ {} }})
    }}
}}
",
            fields.join(","),
            args.join(","),
            init.join(","),
            self.finish,
            views.join(",")
        ))
    }
}

pub(crate) fn emit(f: &IrFunction) -> Result<String, String> {
    Plan::parse(f)
        .and_then(|p| p.emit(f))
        .map_err(|why| format!("--checked-writer {}: {why}", f.name))
}

// @ref LLP 0046.044.008#revision — check the actual appended words
// against the final extent before committing any record or carry.
pub(crate) fn trial(f: &IrFunction, fields: &laser_ir::columns::Plan) -> Result<String, String> {
    let mut plan = Plan::parse(f)?;
    let j = *plan
        .inputs
        .get(&fields.slot)
        .ok_or("missing writer input")?;
    let column = &mut plan.columns[j];
    // columns::plan was recomputed on the same IR. Its only
    // supported lane is a u32 offset into this table or MAX.
    if fields.validator != f.id
        || column.cursor != fields.cursor
        || column.width != 1 << fields.bits
        || !plan.fixed.contains(&j)
        || fields.lanes.is_empty()
    {
        return Err("expected the writer's fixed final extent for machine fields".into());
    }
    for lane in &fields.lanes {
        let mask = column.width - 1;
        writeln!(column.body,
            "if record[{lane}] != u32::MAX && (record[{lane}] >= self.n{j} || record[{lane}] & {mask} != 0) {{return Err(WriterError::Invalid);}}"
        ).unwrap();
    }
    Ok(plan.emit(f)?)
}
