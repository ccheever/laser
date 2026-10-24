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
    out.push_str(include_str!("runtime_host.rs"));
    out.push_str(include_str!("runtime_caps.rs"));
    out.push_str(include_str!("runtime_json.rs"));
    // Records are tuple structs: the IR addresses fields by position.
    for r in &p.records {
        let tys: Vec<_> = r
            .fields
            .iter()
            .map(|(_, t)| format!("pub {}", ty(p, t)))
            .collect();
        let _ = writeln!(
            out,
            "#[derive(Clone, PartialEq, PartialOrd, Debug)]\npub struct R_{}({});",
            r.name,
            tys.join(", ")
        );
    }
    for (i, e) in p.enums.iter().enumerate() {
        let _ = writeln!(
            out,
            "#[derive(Clone, PartialEq, PartialOrd, Debug)]\npub enum E_{} {{",
            e.name
        );
        for (name, payload) in &e.variants {
            if payload.is_empty() {
                let _ = writeln!(out, "    {name},");
            } else {
                let tys: Vec<_> = payload
                    .iter()
                    .map(|t| {
                        let name = ty(p, t);
                        if p.indirect(&Ty::Enum(i), t) {
                            format!("Box<{name}>")
                        } else {
                            name
                        }
                    })
                    .collect();
                let _ = writeln!(out, "    {name}({}),", tys.join(", "));
            }
        }
        out.push_str("}\n");
    }
    out.push_str(&rust_dispatchers(p));
    for f in &p.functions {
        let mut e = Emitter {
            p,
            locals: &f.locals,
            main,
            read_scoped: f.read_scoped.clone(),
            last_check: String::new(),
            next: 0,
            boxed_bindings: vec![],
        };
        let params: Vec<_> = f
            .params
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let local = &f.locals[*l];
                let origin = f.view_origin == Some(i);
                let lifetime = if origin { "'a " } else { "" };
                let t = match &local.ty {
                    Ty::View(t) if origin => format!("&'a [{}]", ty(p, t)),
                    t => ty(p, t),
                };
                match local.hold {
                    Hold::Owned => format!("mut {}: {t}", name(f.locals.as_slice(), *l)),
                    Hold::Ref => format!("{}: &{lifetime}{t}", name(&f.locals, *l)),
                    Hold::MutRef => format!("{}: &{lifetime}mut {t}", name(&f.locals, *l)),
                }
            })
            .collect();
        // A read scope begins with the call; dropping its release ends it.
        let scope = if f.read_scoped.is_empty() {
            ""
        } else {
            "let _rs = rt::Release(rt::mark()); let rs = rt::mark(); "
        };
        // @ref LLP 0001.019#1-zero-copy-apis-a-view-result-with-exactly-one-origin — only the declared origin lends the result
        let generic = if f.view_origin.is_some() { "<'a>" } else { "" };
        let ret = match &f.ret {
            Ty::View(t) if f.view_origin.is_some() => format!("&'a [{}]", ty(p, t)),
            t => ty(p, t),
        };
        // Object accesses dereference raw cell pointers.
        let _ = writeln!(
            out,
            "#[allow(unused_unsafe)]\nfn f_{}{generic}({}) -> {ret} {{ {scope}unsafe {} }}\n",
            f.name,
            params.join(", "),
            e.block(&f.body)
        );
    }
    for (i, t) in p.tests.iter().enumerate() {
        let mut e = Emitter {
            p,
            locals: &t.locals,
            main,
            read_scoped: vec![],
            last_check: String::new(),
            next: 0,
            boxed_bindings: vec![],
        };
        let _ = writeln!(
            out,
            "#[allow(unused_unsafe)]\nfn t_{i}() {{ unsafe {} }}\n",
            e.block(&t.body)
        );
    }
    out.push_str("const TESTS: &[(&str, fn())] = &[\n");
    for (i, t) in p.tests.iter().enumerate() {
        let _ = writeln!(out, "    ({:?}, t_{i}),", t.name);
    }
    out.push_str("];\n");
    match p.main.filter(|_| main) {
        Some(f) => {
            let _ = writeln!(
                out,
                "fn main() {{ f_{}(&caps::new(true)); }}",
                p.functions[f].name
            );
        }
        None => out.push_str("fn main() { rt::main(TESTS) }\n"),
    }
    out
}

fn ty(p: &Program, t: &Ty) -> String {
    match t {
        Ty::Unit | Ty::Never => "()".into(),
        Ty::Caps | Ty::Args | Ty::Console | Ty::Env | Ty::Fs => "caps::Caps".into(),
        Ty::Bool => "bool".into(),
        Ty::Int(k) => int(*k).into(),
        Ty::F64 => "f64".into(),
        Ty::Str => "String".into(),
        Ty::Dir => "caps::Dir".into(),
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
        Ty::Object(i) => format!("rt::Obj<R_{}>", p.records[*i].name),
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
    read_scoped: Vec<LocalId>,
    next: usize,
    boxed_bindings: Vec<LocalId>,
    /// The last write check `checked` produced, repeated before a store.
    last_check: String,
}

/// What an access to a place must be checked for, when it crosses a handle.
#[derive(Clone, Copy)]
enum Check {
    Read,
    Write { structural: bool },
    Reserve(Resv),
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
                "let mut {}: {}{} = {};",
                name(self.locals, *l),
                match self.locals[*l].hold {
                    Hold::Owned => "",
                    Hold::Ref => "&",
                    Hold::MutRef => "&mut ",
                },
                ty(self.p, &self.locals[*l].ty),
                self.expr(init)
            ),
            Stmt::Let(pat, init) => format!(
                "let {} = {};",
                self.pat(pat, Some(&init.ty), &mut vec![]),
                self.expr(init)
            ),
            Stmt::Assign(place, value, old) => {
                self.last_check.clear();
                let (checks, lvalue) =
                    self.checked(place, true, Check::Write { structural: false });
                let recheck = std::mem::take(&mut self.last_check);
                // @ref LLP 0007#checked-assignment-places--2026-10-23 — P59
                let validate = if let Some(old) = old {
                    format!("let {} = {lvalue}; ", name(self.locals, *old))
                } else if place.proj.iter().any(|p| matches!(p, Proj::Index(_))) {
                    format!("let _ = &{lvalue}; ")
                } else {
                    // Fields are statically valid; borrowing here would reject
                    // reinitialization of a moved local or field.
                    String::new()
                };
                let value = self.expr(value);
                format!("{{ {checks}{validate}let v = {value}; {recheck}{lvalue} = v; }}")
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

    /// The statements an access needs first (index operands bound once,
    /// then Pilot's checks), and the place expression itself.
    fn checked(&mut self, place: &Place, mutable: bool, check: Check) -> (String, String) {
        let root = &self.locals[place.root];
        let steps = self.p.steps(&root.ty, place);
        let mut s = match root.hold {
            Hold::Owned => name(self.locals, place.root),
            Hold::Ref | Hold::MutRef => format!("(*{})", name(self.locals, place.root)),
        };
        if self.boxed_bindings.contains(&place.root) {
            s = format!("(*{s})");
        }
        let mut pre = String::new();
        let mut crossings: Vec<(String, Vec<String>)> = vec![];
        for (pos, (proj, base)) in place.proj.iter().zip(&steps).enumerate() {
            let elem = match proj {
                Proj::Index(i) => {
                    if place.proj[..pos]
                        .iter()
                        .any(|p| matches!(p, Proj::Index(_)))
                    {
                        let _ = write!(pre, "let _ = &{s}; ");
                    }
                    self.next += 1;
                    let n = format!("i{}", self.next);
                    let _ = write!(pre, "let {n}: u64 = {}; ", self.expr(i));
                    n
                }
                Proj::TupleField(n) => n.to_string(),
            };
            // Each crossing's path runs to the next crossing, the last one's
            // to the end of the place.
            if matches!(base, Ty::Object(_)) {
                crossings.push((s.clone(), vec![format!("{elem} as u64")]));
            } else if let Some(last) = crossings.last_mut() {
                last.1.push(format!("{elem} as u64"));
            }
            s = match (proj, base) {
                (Proj::Index(_), _) if mutable => format!("(*rt::at_mut(&mut {s}, {elem}))"),
                (Proj::Index(_), _) => format!("(*rt::at(&{s}, {elem}))"),
                (Proj::TupleField(n), Ty::Object(_)) => format!("(*{s}.ptr()).{n}"),
                (Proj::TupleField(n), _) => format!("{s}.{n}"),
            };
        }
        if !self.p.reservations {
            return (pre, s);
        }
        let scoped = self.read_scoped.contains(&place.root);
        for (k, (handle, _)) in crossings.iter().enumerate() {
            if k > 0 {
                let (outer, held) = &crossings[k - 1];
                let _ = write!(
                    pre,
                    "rt::check_read({outer}.addr(), &[{}]); ",
                    held.join(", ")
                );
            }
            if scoped {
                let _ = write!(pre, "rt::touch({handle}.addr(), rs); ");
            }
        }
        if let Some((handle, path)) = crossings.last() {
            let path = path.join(", ");
            let _ = match check {
                Check::Read | Check::Reserve(Resv::Read) => {
                    write!(pre, "rt::check_read({handle}.addr(), &[{path}]); ")
                }
                Check::Write { structural } => {
                    self.last_check =
                        format!("rt::check_write({handle}.addr(), &[{path}], {structural}); ");
                    write!(pre, "{}", self.last_check)
                }
                Check::Reserve(_) => {
                    write!(pre, "rt::check_write({handle}.addr(), &[{path}], true); ")
                }
            };
            if let Check::Reserve(kind) = check {
                let _ = write!(
                    pre,
                    "rt::reserve({handle}.addr(), {}, &[{path}]); ",
                    resv(kind)
                );
            }
        }
        (pre, s)
    }

    /// `make(place)` after the place's checks, as one expression.
    fn access(
        &mut self,
        place: &Place,
        mutable: bool,
        check: Check,
        make: impl FnOnce(String) -> String,
    ) -> String {
        let (pre, lvalue) = self.checked(place, mutable, check);
        if pre.is_empty() {
            make(lvalue)
        } else {
            format!("{{ {pre}{} }}", make(lvalue))
        }
    }

    fn expr(&mut self, e: &Expr) -> String {
        match &e.kind {
            ExprKind::Int(n) => match &e.ty {
                Ty::Int(k) => format!("({n}{})", int(*k)),
                _ => n.to_string(),
            },
            ExprKind::Float(v) => format!("f64::from_bits({}u64)", v.to_bits()),
            ExprKind::Bool(v) => v.to_string(),
            ExprKind::Str(s) => format!("String::from({s:?})"),
            ExprKind::Bytes(v) => format!("{{ let v: Vec<u8> = vec!{v:?}; v }}"),
            ExprKind::Unit => "()".into(),
            ExprKind::Read(place, Use::Copy | Use::Move) => {
                self.access(place, false, Check::Read, |p| p)
            }
            ExprKind::Read(place, Use::Clone) => {
                self.access(place, false, Check::Read, |p| format!("{p}.clone()"))
            }
            ExprKind::Borrow(place) => self.access(place, false, Check::Read, |p| format!("&{p}")),
            // @ref LLP 0007#q3-parser-native-performance--2026-10-23 — P51: shared literal arguments need no per-call allocation
            ExprKind::BorrowTemp(value)
                if matches!(value.kind, ExprKind::Str(_) | ExprKind::Bytes(_)) =>
            {
                let literal = self.expr(value);
                let t = ty(self.p, &value.ty);
                format!(
                    "{{ static S: std::sync::LazyLock<{t}> = std::sync::LazyLock::new(|| {literal}); &*S }}"
                )
            }
            ExprKind::BorrowTemp(value) => format!("&({})", self.expr(value)),
            ExprKind::ViewOf(inner) if inner.ty == Ty::Str => {
                format!("({}).as_bytes()", self.expr(inner))
            }
            ExprKind::ViewOf(inner) => format!("rt::view({})", self.expr(inner)),
            ExprKind::BorrowMut(place) => {
                let check = Check::Write { structural: true };
                self.access(place, true, check, |p| format!("&mut {p}"))
            }
            ExprKind::Reserved(kind, inner) => match &inner.kind {
                ExprKind::Borrow(place) => {
                    self.access(place, false, Check::Reserve(*kind), |p| format!("&{p}"))
                }
                ExprKind::BorrowMut(place) => {
                    self.access(place, true, Check::Reserve(*kind), |p| format!("&mut {p}"))
                }
                other => unreachable!("a reservation of {other:?}"),
            },
            ExprKind::Guard(kind, handle, path, inner) => {
                let (pre, h) = self.checked(handle, false, Check::Read);
                let path: Vec<_> = path
                    .iter()
                    .map(|p| match p {
                        Proj::Index(i) => format!("({}) as u64", self.expr(i)),
                        Proj::TupleField(n) => format!("{n}u64"),
                    })
                    .collect();
                format!(
                    "{{ let _g = rt::Release(rt::mark()); {pre}rt::reserve({h}.addr(), {}, &[{}]); {} }}",
                    resv(*kind),
                    path.join(", "),
                    self.expr(inner)
                )
            }
            ExprKind::Call(f, args) => {
                let reserving = args
                    .iter()
                    .any(|a| matches!(a.kind, ExprKind::Reserved(..)));
                let args: Vec<_> = args.iter().map(|a| self.expr(a)).collect();
                let call = format!("f_{}({})", self.p.functions[*f].name, args.join(", "));
                released(reserving, call)
            }
            ExprKind::Builtin(op, args) => {
                let reserving = args
                    .iter()
                    .any(|a| matches!(a.kind, ExprKind::Reserved(..)));
                let call = self.builtin(*op, &e.ty, args);
                released(reserving, call)
            }
            ExprKind::Variant(v, payload) => {
                let payload: Vec<_> = payload
                    .iter()
                    .map(|x| {
                        let value = self.expr(x);
                        if self.p.indirect(&e.ty, &x.ty) {
                            format!("Box::new({value})")
                        } else {
                            value
                        }
                    })
                    .collect();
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
                    Ty::Object(i) => {
                        format!(
                            "rt::Obj::new(R_{}({}))",
                            self.p.records[*i].name,
                            xs.join(", ")
                        )
                    }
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
                let (a, b) = (self.expr(a), self.expr(b));
                let b = if matches!(op, ArithOp::Shl | ArithOp::Shr) {
                    format!("({b}) as i128")
                } else {
                    b
                };
                format!("rt::k_{}::{f}({a}, {b})", k.name())
            }
            ExprKind::FloatArith(op, a, b) => {
                let op = match op {
                    ArithOp::Add => "+",
                    ArithOp::Sub => "-",
                    ArithOp::Mul => "*",
                    ArithOp::Div => "/",
                    ArithOp::Rem => "%",
                    _ => unreachable!(),
                };
                format!("({} {op} {})", self.expr(a), self.expr(b))
            }
            ExprKind::FloatNeg(a) => format!("(-{})", self.expr(a)),
            ExprKind::FloatCast(a) => format!("({} as f64)", self.expr(a)),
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
                    let mut guards = vec![];
                    let pat = self.pat(&arm.pat, Some(&scrutinee.ty), &mut guards);
                    if let Some(g) = &arm.guard {
                        guards.push(self.expr(g));
                    }
                    let guard = if guards.is_empty() {
                        String::new()
                    } else {
                        format!(" if {}", guards.join(" && "))
                    };
                    let _ = writeln!(s, "{pat}{guard} => {{ {} }}", self.expr(&arm.body));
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
                    Ty::Bytes => Ty::Int(laser_sema::types::IntKind::U8),
                    _ => Ty::Unit,
                };
                format!(
                    "{}for {} in ({}){} {}",
                    label_def(label),
                    self.pat(pat, Some(&elem), &mut vec![]),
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
            // Typed, so methods called on the never-produced value resolve.
            ExprKind::Trapped(code, message, inner) => {
                let pre = match &inner.kind {
                    ExprKind::Read(place, _)
                    | ExprKind::Borrow(place)
                    | ExprKind::BorrowMut(place) => self.checked(place, false, Check::Read).0,
                    _ => String::new(),
                };
                let t = ty(self.p, &inner.ty);
                let t = match inner.kind {
                    ExprKind::Borrow(_) | ExprKind::BorrowTemp(_) => format!("&{t}"),
                    ExprKind::BorrowMut(_) => format!("&mut {t}"),
                    _ => t,
                };
                format!("{{ {pre}let t: {t} = rt::trap({code:?}, {message:?}); t }}")
            }
        }
    }

    fn builtin(&mut self, op: Builtin, result: &Ty, args: &[Expr]) -> String {
        if op == Builtin::StrAppendPlace {
            let ExprKind::BorrowMut(place) = &args[0].kind else {
                unreachable!()
            };
            let dst = self.access(place, true, Check::Read, |p| format!("&mut {p}"));
            let mut s = format!("{{ let dst = {dst}; ");
            for (i, arg) in args[1..].iter().enumerate() {
                let _ = write!(s, "let suffix{i} = {}; ", self.expr(arg));
            }
            s.push_str("let mut text = std::mem::take(dst); ");
            for i in 0..args.len() - 1 {
                let _ = write!(s, "text.push_str(suffix{i}); ");
            }
            s.push_str("text }");
            return s;
        }
        let a: Vec<_> = args.iter().map(|x| self.expr(x)).collect();
        match op {
            Builtin::StrAppendPlace => unreachable!(),
            Builtin::BytesGet => format!("({}).get(({}) as usize).copied()", a[0], a[1]),
            Builtin::ListClear => format!("({}).clear()", a[0]),
            Builtin::ListReverse => format!("({}).reverse()", a[0]),
            Builtin::ListEmpty => format!("<{}>::new()", ty(self.p, result)),
            Builtin::ListLast => format!("({}).last().cloned()", a[0]),
            Builtin::ListCallback(method, target) => {
                use ListCallback::*;
                let xs = &a[0];
                let tag = matches!(target, CallbackTarget::Dynamic(_))
                    .then(|| a.last().unwrap().as_str());
                let call = rust_callback_call(self.p, target, tag, &["x".into()]);
                let predicate = rust_callback_call(self.p, target, tag, &["(*x).clone()".into()]);
                match method {
                    Map => format!(
                        "({xs}).iter().cloned().map(|x| {call}).collect::<{}>()",
                        ty(self.p, result)
                    ),
                    Filter => format!(
                        "({xs}).iter().cloned().filter(|x| {predicate}).collect::<{}>()",
                        ty(self.p, result)
                    ),
                    Any => format!("({xs}).iter().cloned().any(|x| {call})"),
                    All => format!("({xs}).iter().cloned().all(|x| {call})"),
                    Fold => {
                        let call =
                            rust_callback_call(self.p, target, tag, &["acc".into(), "x".into()]);
                        format!("({xs}).iter().cloned().fold({}, |acc, x| {call})", a[1])
                    }
                    Each => format!("{{ for x in ({xs}).iter().cloned() {{ {call}; }} }}"),
                    Find => format!("({xs}).iter().cloned().find(|x| {predicate})"),
                    SortBy => {
                        let call = rust_callback_call(
                            self.p,
                            target,
                            tag,
                            &["(*x).clone()".into(), "(*y).clone()".into()],
                        );
                        format!(
                            "rt::stable_sort_by({xs}, |x, y| match {call} {{ E_prelude_Ordering::Less => std::cmp::Ordering::Less, E_prelude_Ordering::Equal => std::cmp::Ordering::Equal, E_prelude_Ordering::Greater => std::cmp::Ordering::Greater }})"
                        )
                    }
                }
            }
            Builtin::ListInsert => format!(
                "{{ let xs = {}; let i = {} as usize; let x = {}; if i > xs.len() {{ rt::trap(\"E_INDEX_OUT_OF_RANGE\", \"collection index outside bounds\"); }} xs.insert(i, x); }}",
                a[0], a[1], a[2]
            ),
            Builtin::ListRemove => format!(
                "{{ let xs = {}; let i = {} as usize; if i >= xs.len() {{ rt::trap(\"E_INDEX_OUT_OF_RANGE\", \"collection index outside bounds\"); }} xs.remove(i) }}",
                a[0], a[1]
            ),
            Builtin::ListGet => format!("({}).get({} as usize).cloned()", a[0], a[1]),
            Builtin::ListFirst => format!("({}).first().cloned()", a[0]),
            Builtin::ListContains => format!("({}).contains({})", a[0], a[1]),
            Builtin::ListIndexOf => format!(
                "{{ let xs = {}; let item = {}; xs.iter().position(|x| x == item).map(|i| i as u64) }}",
                a[0], a[1]
            ),
            Builtin::ListSort => format!(
                "({}).sort_by(|x, y| x.partial_cmp(y).unwrap_or_else(|| rt::trap(\"E_TYPE_MISMATCH\", \"unordered values\")))",
                a[0]
            ),
            Builtin::ListTake => format!(
                "({}).iter().take({} as usize).cloned().collect::<{}>()",
                a[0],
                a[1],
                ty(self.p, result)
            ),
            Builtin::ListSkip => format!(
                "({}).iter().skip({} as usize).cloned().collect::<{}>()",
                a[0],
                a[1],
                ty(self.p, result)
            ),
            Builtin::ListZip => format!(
                "({}).iter().cloned().zip(({}).iter().cloned()).collect::<{}>()",
                a[0],
                a[1],
                ty(self.p, result)
            ),
            Builtin::ListEnumerate => format!(
                "({}).iter().cloned().enumerate().map(|(i, x)| (i as u64, x)).collect::<{}>()",
                a[0],
                ty(self.p, result)
            ),
            Builtin::ListPop => format!("({}).pop()", a[0]),
            Builtin::ListPush => format!("({}).push({})", a[0], a[1]),
            Builtin::ByteExtend => format!("({}).extend_from_slice({})", a[0], a[1]),
            Builtin::ListExtend => format!("({}).extend({})", a[0], a[1]),
            Builtin::ListJoin => format!("({}).join(({}).as_str())", a[0], a[1]),
            Builtin::BytesSlice => format!("rt::bytes_slice({}, {}, {})", a[0], a[1], a[2]),
            Builtin::ListSlice => format!("rt::list_slice({}, {}, {})", a[0], a[1], a[2]),
            Builtin::Len => format!("(({}).len() as u64)", a[0]),
            Builtin::StrStripPrefix => format!(
                "({}).strip_prefix(({}).as_str()).map(str::to_string)",
                a[0], a[1]
            ),
            Builtin::StrStripSuffix => format!(
                "({}).strip_suffix(({}).as_str()).map(str::to_string)",
                a[0], a[1]
            ),
            Builtin::StrSlice => format!("rt::str_slice({}, {}, {})", a[0], a[1], a[2]),
            Builtin::StrBytes => format!("({}).as_bytes().to_vec()", a[0]),
            Builtin::BytesToList => format!("({}).clone()", a[0]),
            Builtin::ViewToList => format!("({}).to_vec()", a[0]),
            Builtin::BytesFromList => a[0].clone(),
            Builtin::StrFromUtf8 => format!("rt::from_utf8({})", a[0]),
            Builtin::IsNone => format!("({}).is_none()", a[0]),
            Builtin::IsSome => format!("({}).is_some()", a[0]),
            Builtin::Clone => format!("({}).clone()", a[0]),
            Builtin::CapsFake => "caps::new(false)".into(),
            Builtin::ArgsList => format!("caps::args({})", a[0]),
            Builtin::ArgsSet => format!("caps::args_set({}, {})", a[0], a[1]),
            Builtin::ConsoleOutput => format!("caps::output({})", a[0]),
            Builtin::EnvGet => format!("caps::env_get({}, {})", a[0], a[1]),
            Builtin::EnvSet => format!("caps::env_set({}, {}, {})", a[0], a[1], a[2]),
            Builtin::FsSeed => format!("caps::seed({}, {}, {})", a[0], a[1], a[2]),
            Builtin::FsReadDir | Builtin::FsWriteDir => format!(
                "caps::read_dir({}, {}, {})",
                a[0],
                a[1],
                op == Builtin::FsWriteDir
            ),
            Builtin::DirRead => format!("caps::read({}, {})", a[0], a[1]),
            Builtin::DirWrite => format!("caps::change({}, {}, Some({}), 0)", a[0], a[1], a[2]),
            Builtin::DirCreate | Builtin::DirRemove => format!(
                "caps::change({}, {}, None, {})",
                a[0],
                a[1],
                if op == Builtin::DirCreate { 1 } else { 2 }
            ),
            Builtin::DirSub => format!("caps::sub({}, {})", a[0], a[1]),
            Builtin::DirList => format!("caps::list({})", a[0]),
            Builtin::DirReadOnly => format!("caps::read_only({})", a[0]),
            Builtin::Print => format!("caps::print({}, {})", a[0], a[1]),
            Builtin::NumberFromInt => format!("R_prelude_Number(({}).to_string())", a[0]),
            Builtin::NumberToFloat => format!("json::number_float(&({}).0)", a[0]),
            Builtin::JsonPrint => format!("json::print({}, {})", a[0], a[1]),
            Builtin::FloatIsNan => format!("({}).is_nan()", a[0]),
            Builtin::FloatToString => format!("({}).to_string()", a[0]),
            Builtin::IntToString => format!("({}).to_string()", a[0]),
            Builtin::StrRepeat => format!("rt::str_repeat({}, {})", a[0], a[1]),
            Builtin::StrSplit => format!(
                "({}).split(({}).as_str()).map(str::to_string).collect::<Vec<String>>()",
                a[0], a[1]
            ),
            Builtin::StrStartsWith => format!("({}).starts_with(({}).as_str())", a[0], a[1]),
            Builtin::StrEndsWith => format!("({}).ends_with(({}).as_str())", a[0], a[1]),
            Builtin::StrConcat => format!("format!(\"{{}}{{}}\", {}, {})", a[0], a[1]),
            Builtin::StrAppend => format!(
                "{{ let mut text = {}; text.push_str({}); text }}",
                a[0], a[1]
            ),
            Builtin::IntParse(k) => {
                let (lo, hi) = k.range();
                format!("parse_int({}, {lo}, {hi}).map(|n| n as {})", a[0], int(k))
            }
            Builtin::IntTryFrom(k) => {
                if args[0].ty == Ty::F64 {
                    format!("rt::k_{}::try_from_float({})", k.name(), a[0])
                } else {
                    format!("rt::k_{}::try_from(({}) as i128)", k.name(), a[0])
                }
            }
            Builtin::Int(op) => {
                let Ty::Int(k) = &args[0].ty else {
                    unreachable!("integer method on {:?}", args[0].ty)
                };
                format!("rt::k_{}::{}({})", k.name(), op.name(), a.join(", "))
            }
        }
    }

    /// A pattern; `scrutinee` is the matched type, which names variants and records.
    fn pat(&mut self, pat: &Pat, scrutinee: Option<&Ty>, guards: &mut Vec<String>) -> String {
        match pat {
            Pat::Wild => "_".into(),
            // Bindings through a reference keep the default binding mode.
            Pat::Bind(l) if self.locals[*l].hold == Hold::Owned => {
                format!("mut {}", name(self.locals, *l))
            }
            Pat::Bind(l) => name(self.locals, *l),
            Pat::Int(n) => n.to_string(),
            Pat::Bool(v) => v.to_string(),
            Pat::Str(s) => {
                self.next += 1;
                let binding = format!("lit_{}", self.next);
                guards.push(format!("{binding}.as_str() == {s:?}"));
                binding
            }
            Pat::Range(lo, hi, inclusive) => {
                format!("{lo}..{}{hi}", if *inclusive { "=" } else { "" })
            }
            Pat::Tuple(ps) => {
                let tys = scrutinee.map(|t| self.p.field_tys(t)).unwrap_or_default();
                let ps: Vec<_> = ps
                    .iter()
                    .enumerate()
                    .map(|(i, p)| self.pat(p, tys.get(i), guards))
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
                        .map(|(i, f)| {
                            if scrutinee.is_some_and(|t| {
                                payload.get(i).is_some_and(|p| self.p.indirect(t, p))
                            }) {
                                if let Pat::Bind(l) = f {
                                    self.boxed_bindings.push(*l);
                                }
                            }
                            self.pat(f, payload.get(i), guards)
                        })
                        .collect();
                    format!("{head}({})", fs.join(", "))
                }
            }
        }
    }
}

/// A call whose reserved arguments are released when it returns.
fn released(reserving: bool, call: String) -> String {
    if reserving {
        format!("{{ let _m = rt::Release(rt::mark()); {call} }}")
    } else {
        call
    }
}

fn resv(kind: Resv) -> &'static str {
    match kind {
        Resv::Read => "rt::READ",
        Resv::Exclusive => "rt::EXCLUSIVE",
        Resv::Iteration => "rt::ITERATION",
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

fn rust_callback_call(
    p: &Program,
    target: CallbackTarget,
    tag: Option<&str>,
    args: &[String],
) -> String {
    let f = p.callback_function(target);
    let mut values: Vec<_> = f
        .params
        .iter()
        .zip(args)
        .map(|(local, arg)| {
            if f.locals[*local].hold == Hold::Owned {
                arg.clone()
            } else {
                format!("&({arg})")
            }
        })
        .collect();
    let name = match target {
        CallbackTarget::Static(_) => format!("f_{}", f.name),
        CallbackTarget::Dynamic(i) => {
            values.insert(0, tag.unwrap().into());
            format!("callback_{i}")
        }
    };
    format!("{name}({})", values.join(", "))
}

fn rust_dispatchers(p: &Program) -> String {
    let mut out = String::new();
    for (i, set) in p.callback_sets.iter().enumerate() {
        let f = &p.functions[set[0]];
        let mut params = vec!["tag: u64".into()];
        let mut args = vec![];
        for (j, local) in f.params.iter().enumerate() {
            let l = &f.locals[*local];
            params.push(format!(
                "arg{j}: {}{}",
                if l.hold == Hold::Owned { "" } else { "&" },
                ty(p, &l.ty)
            ));
            args.push(format!("arg{j}"));
        }
        let _ = writeln!(
            out,
            "fn callback_{i}({}) -> {} {{ match tag {{",
            params.join(", "),
            ty(p, &f.ret)
        );
        for index in set {
            let _ = writeln!(
                out,
                "{index} => f_{}({}),",
                p.functions[*index].name,
                args.join(", ")
            );
        }
        out.push_str(
            "_ => rt::trap(\"E_NOT_CALLABLE\", \"invalid native function handle\"), } }\n",
        );
    }
    out
}
