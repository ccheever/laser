//! Rust emit of the native IR: values become owned Rust values, default-mode
//! parameters shared references, `inout` mutable references, views slices.
//! rustc then rechecks the ownership decisions the IR made.
//! @ref LLP 0001.018#5-targets-in-v02 — the Rust emitter's representation

use crate::ir::*;
use laser_sema::types::IntKind;
use std::fmt::Write;

const RUNTIME: &str = include_str!("runtime.rs");

/// The whole program; `main` selects `fn main` over the test harness.
pub fn emit(p: &Program, main: bool) -> String {
    let mut out = String::from(RUNTIME);
    // Records are tuple structs: the IR addresses fields by position.
    for r in &p.records {
        let tys: Vec<_> = r
            .fields
            .iter()
            .map(|(_, t)| format!("pub {}", ty(p, t)))
            .collect();
        let _ = writeln!(
            out,
            "#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]\npub struct R_{}({});",
            r.name,
            tys.join(", ")
        );
    }
    for e in &p.enums {
        let _ = writeln!(
            out,
            "#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]\npub enum E_{} {{",
            e.name
        );
        for (name, payload) in &e.variants {
            if payload.is_empty() {
                let _ = writeln!(out, "    {name},");
            } else {
                let tys: Vec<_> = payload.iter().map(|t| ty(p, t)).collect();
                let _ = writeln!(out, "    {name}({}),", tys.join(", "));
            }
        }
        out.push_str("}\n");
    }
    for f in &p.functions {
        let mut e = Emitter {
            p,
            locals: &f.locals,
            main,
        };
        let params: Vec<_> = f
            .params
            .iter()
            .map(|l| {
                let local = &f.locals[*l];
                let t = ty(p, &local.ty);
                match local.hold {
                    Hold::Owned => format!("mut {}: {t}", name(f.locals.as_slice(), *l)),
                    Hold::Ref => format!("{}: &{t}", name(&f.locals, *l)),
                    Hold::MutRef => format!("{}: &mut {t}", name(&f.locals, *l)),
                }
            })
            .collect();
        let _ = writeln!(
            out,
            "fn f_{}({}) -> {} {}\n",
            f.name,
            params.join(", "),
            ty(p, &f.ret),
            e.block(&f.body)
        );
    }
    for (i, t) in p.tests.iter().enumerate() {
        let mut e = Emitter {
            p,
            locals: &t.locals,
            main,
        };
        let _ = writeln!(out, "fn t_{i}() {}\n", e.block(&t.body));
    }
    out.push_str("const TESTS: &[(&str, fn())] = &[\n");
    for (i, t) in p.tests.iter().enumerate() {
        let _ = writeln!(out, "    ({:?}, t_{i}),", t.name);
    }
    out.push_str("];\n");
    match p.main.filter(|_| main) {
        Some(f) => {
            let _ = writeln!(out, "fn main() {{ f_{}(()); }}", p.functions[f].name);
        }
        None => out.push_str("fn main() { rt::main(TESTS) }\n"),
    }
    out
}

fn ty(p: &Program, t: &Ty) -> String {
    match t {
        Ty::Unit | Ty::Never | Ty::Caps | Ty::Console => "()".into(),
        Ty::Bool => "bool".into(),
        Ty::Int(k) => int(*k).into(),
        Ty::Str => "String".into(),
        Ty::Bytes => "Vec<u8>".into(),
        Ty::List(t) => format!("Vec<{}>", ty(p, t)),
        Ty::View(t) => format!("&[{}]", ty(p, t)),
        Ty::Tuple(ts) => format!(
            "({},)",
            ts.iter().map(|t| ty(p, t)).collect::<Vec<_>>().join(", ")
        ),
        Ty::Option(t) => format!("Option<{}>", ty(p, t)),
        Ty::Result(t, e) => format!("Result<{}, {}>", ty(p, t), ty(p, e)),
        Ty::Enum(i) => format!("E_{}", p.enums[*i].name),
        Ty::Record(i) => format!("R_{}", p.records[*i].name),
        Ty::Utf8Error => "rt::Utf8Error".into(),
    }
}

fn int(k: IntKind) -> &'static str {
    match k {
        IntKind::I8 => "i8",
        IntKind::I16 => "i16",
        IntKind::I32 => "i32",
        IntKind::I64 | IntKind::I53 => "i64",
        IntKind::U8 => "u8",
        IntKind::U16 => "u16",
        IntKind::U32 => "u32",
        IntKind::U64 | IntKind::Size => "u64",
    }
}

fn name(locals: &[Local], l: LocalId) -> String {
    format!("l{l}_{}", locals[l].name)
}

struct Emitter<'a> {
    p: &'a Program,
    locals: &'a [Local],
    /// A failed assertion traps in a program and fails the test in a test.
    main: bool,
}

impl Emitter<'_> {
    fn block(&mut self, b: &Block) -> String {
        let mut s = String::from("{\n");
        for stmt in &b.stmts {
            s.push_str(&self.stmt(stmt));
            s.push('\n');
        }
        if let Some(tail) = &b.tail {
            s.push_str(&self.expr(tail));
            s.push('\n');
        }
        s.push('}');
        s
    }

    fn stmt(&mut self, stmt: &Stmt) -> String {
        match stmt {
            Stmt::Let(Pat::Bind(l), init) => format!(
                "let mut {}: {} = {};",
                name(self.locals, *l),
                ty(self.p, &self.locals[*l].ty),
                self.expr(init)
            ),
            Stmt::Let(pat, init) => format!(
                "let {} = {};",
                self.pat(pat, Some(&init.ty)),
                self.expr(init)
            ),
            Stmt::Assign(place, value) => {
                // Evaluate the value before taking the place mutably.
                format!(
                    "{{ let v = {}; {} = v; }}",
                    self.expr(value),
                    self.place(place, true)
                )
            }
            Stmt::Expr(e) => format!("{};", self.expr(e)),
            Stmt::Assert(e) => format!(
                "if !({}) {{ {} }}",
                self.expr(e),
                if self.main {
                    "rt::trap(\"E_ASSERT_FAILED\", \"assertion failed\")"
                } else {
                    "rt::assert_failed()"
                }
            ),
        }
    }

    /// A place expression denoting the value itself, dereferencing aliases.
    fn place(&mut self, place: &Place, mutable: bool) -> String {
        let local = &self.locals[place.root];
        let mut s = match local.hold {
            Hold::Owned => name(self.locals, place.root),
            Hold::Ref | Hold::MutRef => format!("(*{})", name(self.locals, place.root)),
        };
        for proj in &place.proj {
            s = match proj {
                Proj::Index(i) if mutable => format!("(*rt::at_mut(&mut {s}, {}))", self.expr(i)),
                Proj::Index(i) => format!("(*rt::at(&{s}, {}))", self.expr(i)),
                Proj::TupleField(n) => format!("{s}.{n}"),
            };
        }
        s
    }

    fn expr(&mut self, e: &Expr) -> String {
        match &e.kind {
            ExprKind::Int(n) => match &e.ty {
                Ty::Int(k) => format!("({n}{})", int(*k)),
                _ => n.to_string(),
            },
            ExprKind::Bool(v) => v.to_string(),
            ExprKind::Str(s) => format!("String::from({s:?})"),
            ExprKind::Unit => "()".into(),
            ExprKind::Read(place, Use::Copy | Use::Move) => self.place(place, false),
            ExprKind::Read(place, Use::Clone) => format!("{}.clone()", self.place(place, false)),
            ExprKind::Borrow(place) => format!("&{}", self.place(place, false)),
            ExprKind::BorrowTemp(value) => format!("&({})", self.expr(value)),
            ExprKind::BorrowMut(place) => format!("&mut {}", self.place(place, true)),
            ExprKind::ViewOf(inner) => format!("rt::view({})", self.expr(inner)),
            ExprKind::Call(f, args) => {
                let args: Vec<_> = args.iter().map(|a| self.expr(a)).collect();
                format!("f_{}({})", self.p.functions[*f].name, args.join(", "))
            }
            ExprKind::Builtin(op, args) => self.builtin(*op, &e.ty, args),
            ExprKind::Variant(v, payload) => {
                let payload: Vec<_> = payload.iter().map(|x| self.expr(x)).collect();
                let head = match &e.ty {
                    Ty::Option(_) => ["None", "Some"][*v].to_string(),
                    Ty::Result(..) => ["Ok", "Err"][*v].to_string(),
                    Ty::Enum(i) => {
                        let en = &self.p.enums[*i];
                        format!("E_{}::{}", en.name, en.variants[*v].0)
                    }
                    other => unreachable!("variant of {other:?}"),
                };
                if payload.is_empty() {
                    head
                } else {
                    format!("{head}({})", payload.join(", "))
                }
            }
            ExprKind::Tuple(xs) => {
                let xs: Vec<_> = xs.iter().map(|x| self.expr(x)).collect();
                match &e.ty {
                    Ty::Record(i) => format!("R_{}({})", self.p.records[*i].name, xs.join(", ")),
                    _ => format!("({},)", xs.join(", ")),
                }
            }
            ExprKind::List(xs) => {
                let xs: Vec<_> = xs.iter().map(|x| self.expr(x)).collect();
                format!("<{}>::from([{}])", ty(self.p, &e.ty), xs.join(", "))
            }
            ExprKind::Arith(op, k, a, b) => {
                let f = match op {
                    ArithOp::Add => "add",
                    ArithOp::Sub => "sub",
                    ArithOp::Mul => "mul",
                    ArithOp::Div => "div",
                    ArithOp::Rem => "rem",
                    ArithOp::BitAnd => "and",
                    ArithOp::BitOr => "or",
                    ArithOp::BitXor => "xor",
                    ArithOp::Shl => "shl",
                    ArithOp::Shr => "shr",
                };
                format!(
                    "rt::k_{}::{f}({}, {})",
                    k.name(),
                    self.expr(a),
                    self.expr(b)
                )
            }
            ExprKind::Compare(op, a, b) => {
                let op = match op {
                    CmpOp::Eq => "==",
                    CmpOp::Ne => "!=",
                    CmpOp::Lt => "<",
                    CmpOp::Le => "<=",
                    CmpOp::Gt => ">",
                    CmpOp::Ge => ">=",
                };
                let (a, b) = (self.expr(a), self.expr(b));
                if matches!(
                    &e.kind,
                    ExprKind::Compare(_, x, _) if matches!(x.kind, ExprKind::Borrow(_) | ExprKind::BorrowTemp(_))
                ) {
                    format!("(*{a} {op} *{b})")
                } else {
                    format!("({a} {op} {b})")
                }
            }
            ExprKind::And(a, b) => format!("({} && {})", self.expr(a), self.expr(b)),
            ExprKind::Or(a, b) => format!("({} || {})", self.expr(a), self.expr(b)),
            ExprKind::Not(a) => format!("(!{})", self.expr(a)),
            ExprKind::Neg(k, a) => format!("rt::k_{}::neg({})", k.name(), self.expr(a)),
            ExprKind::Cast(k, a) => format!("rt::k_{}::fit(({}) as i128)", k.name(), self.expr(a)),
            ExprKind::If(c, t, f) => {
                let mut s = format!("if {} {}", self.expr(c), self.block(t));
                if let Some(f) = f {
                    s.push_str(" else ");
                    s.push_str(&self.block(f));
                }
                s
            }
            ExprKind::Match(scrutinee, arms) => {
                let mut s = format!("match {} {{\n", self.expr(scrutinee));
                for arm in arms {
                    let guard = match &arm.guard {
                        Some(g) => format!(" if {}", self.expr(g)),
                        None => String::new(),
                    };
                    let _ = writeln!(
                        s,
                        "{}{guard} => {{ {} }}",
                        self.pat(&arm.pat, Some(&scrutinee.ty)),
                        self.expr(&arm.body)
                    );
                }
                s.push('}');
                s
            }
            ExprKind::Block(b) => self.block(b),
            ExprKind::While(label, c, body) => {
                format!(
                    "{}while {} {}",
                    label_def(label),
                    self.expr(c),
                    self.block(body)
                )
            }
            ExprKind::Loop(label, body) => format!("{}loop {}", label_def(label), self.block(body)),
            ExprKind::ForRange(label, l, lo, hi, inclusive, body) => format!(
                "{}for {} in ({})..{}({}) {}",
                label_def(label),
                name(self.locals, *l),
                self.expr(lo),
                if *inclusive { "=" } else { "" },
                self.expr(hi),
                self.block(body)
            ),
            ExprKind::ForEach(label, pat, source, owned, body) => {
                let elem = match &source.ty {
                    Ty::List(t) | Ty::View(t) => (**t).clone(),
                    _ => Ty::Unit,
                };
                format!(
                    "{}for {} in ({}){} {}",
                    label_def(label),
                    self.pat(pat, Some(&elem)),
                    self.expr(source),
                    if *owned { "" } else { ".iter()" },
                    self.block(body)
                )
            }
            ExprKind::Return(None) => "return".into(),
            ExprKind::Return(Some(v)) => format!("return {}", self.expr(v)),
            ExprKind::Break(label) => format!("break{}", label_use(label)),
            ExprKind::Continue(label) => format!("continue{}", label_use(label)),
            ExprKind::Trap(code, message) => format!("rt::trap({code:?}, {message:?})"),
        }
    }

    fn builtin(&mut self, op: Builtin, result: &Ty, args: &[Expr]) -> String {
        let a: Vec<_> = args.iter().map(|x| self.expr(x)).collect();
        match op {
            Builtin::ListEmpty => format!("<{}>::new()", ty(self.p, result)),
            Builtin::ListPush => format!("({}).push({})", a[0], a[1]),
            Builtin::Len => format!("(({}).len() as u64)", a[0]),
            Builtin::StrBytes => format!("({}).as_bytes().to_vec()", a[0]),
            Builtin::BytesToList => format!("({}).clone()", a[0]),
            Builtin::BytesFromList => a[0].clone(),
            Builtin::StrFromUtf8 => format!("rt::from_utf8({})", a[0]),
            Builtin::IsNone => format!("({}).is_none()", a[0]),
            Builtin::IsSome => format!("({}).is_some()", a[0]),
            Builtin::Clone => format!("({}).clone()", a[0]),
            Builtin::Print => format!("rt::print({})", a[1]),
            Builtin::IntToString => format!("({}).to_string()", a[0]),
            Builtin::StrConcat => format!("format!(\"{{}}{{}}\", {}, {})", a[0], a[1]),
            Builtin::Int(op) => {
                let Ty::Int(k) = &args[0].ty else {
                    unreachable!("integer method on {:?}", args[0].ty)
                };
                format!("rt::k_{}::{}({})", k.name(), op.name(), a.join(", "))
            }
        }
    }

    /// A pattern; `scrutinee` is the matched type, which names variants and records.
    fn pat(&mut self, pat: &Pat, scrutinee: Option<&Ty>) -> String {
        match pat {
            Pat::Wild => "_".into(),
            // Bindings through a reference keep the default binding mode.
            Pat::Bind(l) if self.locals[*l].hold == Hold::Owned => {
                format!("mut {}", name(self.locals, *l))
            }
            Pat::Bind(l) => name(self.locals, *l),
            Pat::Int(n) => n.to_string(),
            Pat::Bool(v) => v.to_string(),
            Pat::Range(lo, hi, inclusive) => {
                format!("{lo}..{}{hi}", if *inclusive { "=" } else { "" })
            }
            Pat::Tuple(ps) => {
                let tys = scrutinee.map(|t| self.p.field_tys(t)).unwrap_or_default();
                let ps: Vec<_> = ps
                    .iter()
                    .enumerate()
                    .map(|(i, p)| self.pat(p, tys.get(i)))
                    .collect();
                match scrutinee {
                    Some(Ty::Record(i)) => {
                        format!("R_{}({})", self.p.records[*i].name, ps.join(", "))
                    }
                    _ => format!("({},)", ps.join(", ")),
                }
            }
            Pat::Variant(v, fields) => {
                let (head, payload) = match scrutinee {
                    Some(Ty::Option(t)) => (["None", "Some"][*v].to_string(), vec![(**t).clone()]),
                    Some(Ty::Result(t, e)) => (
                        ["Ok", "Err"][*v].to_string(),
                        vec![[(**t).clone(), (**e).clone()][*v].clone()],
                    ),
                    Some(Ty::Enum(i)) => {
                        let en = &self.p.enums[*i];
                        (
                            format!("E_{}::{}", en.name, en.variants[*v].0),
                            en.variants[*v].1.clone(),
                        )
                    }
                    _ => ("_".into(), vec![]),
                };
                if fields.is_empty() {
                    head
                } else {
                    let fs: Vec<_> = fields
                        .iter()
                        .enumerate()
                        .map(|(i, f)| self.pat(f, payload.get(i)))
                        .collect();
                    format!("{head}({})", fs.join(", "))
                }
            }
        }
    }
}

fn label_def(label: &Option<String>) -> String {
    label
        .as_ref()
        .map(|l| format!("'l_{l}: "))
        .unwrap_or_default()
}

fn label_use(label: &Option<String>) -> String {
    label
        .as_ref()
        .map(|l| format!(" 'l_{l}"))
        .unwrap_or_default()
}
