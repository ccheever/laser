//! C lowering of the native IR. Expressions flatten into temporaries so that
//! evaluation is left to right as in Pilot, including which of two traps
//! fires first. Owned temporaries drop at the end of their statement unless a
//! consumer takes them; owned locals drop at block exit and on every jump.
//! @ref LLP 0001.004#2-native — C lowering, the standalone native route

use crate::{
    c_types::{Types, primitive, variants},
    ir::*,
};
use std::fmt::Write;

const RUNTIME: &str = include_str!("runtime.h");

/// The whole program; `main` selects `fn main` over the test harness.
pub fn emit(p: &Program, main: bool) -> String {
    let mut types = Types::default();
    let mut protos = String::new();
    let mut bodies = String::new();
    for f in &p.functions {
        let mut fx = Fx::new(p, &mut types, &f.locals, Some(f.ret.clone()), main);
        let sig = fx.signature(f);
        let _ = writeln!(protos, "{sig};");
        bodies.push_str(&fx.function(f, &sig));
    }
    for (i, t) in p.tests.iter().enumerate() {
        let mut fx = Fx::new(p, &mut types, &t.locals, None, main);
        fx.out.push_str(&format!("static void t_{i}(void) "));
        fx.block_into(&t.body, None);
        bodies.push_str(&fx.out);
    }
    let defs = types.emit(p);
    let mut out = String::from(RUNTIME);
    out.push_str(include_str!("runtime_float.h"));
    out.push_str(include_str!("runtime_host.h"));
    out.push_str(include_str!("runtime_json.h"));
    out.push_str(&defs);
    out.push_str(&emit_json(p, &mut types));
    out.push_str(&protos);
    out.push_str(&bodies);
    if let Some(f) = p.main.filter(|_| main) {
        let _ = writeln!(
            out,
            "int main(void) {{\n    f_{}(0);\n    fflush(stdout);\n    return 0;\n}}",
            p.functions[f].name
        );
        return out;
    }
    out.push_str("static const char *lsr_names[] = {");
    for t in &p.tests {
        let _ = write!(out, "{}, ", c_string(t.name.as_bytes()));
    }
    out.push_str("0};\nstatic void (*lsr_tests[])(void) = {");
    for i in 0..p.tests.len() {
        let _ = write!(out, "t_{i}, ");
    }
    let _ = write!(
        out,
        "0}};\nint main(int argc, char **argv) {{\n    int n = {};\n    if (argc > 1 && strcmp(argv[1], \"--list\") == 0) {{\n        for (int i = 0; i < n; i++) printf(\"%s\\n\", lsr_names[i]);\n    }} else if (argc > 1) {{\n        long i = strtol(argv[1], 0, 10);\n        if (i < 0 || i >= n) return 2;\n        lsr_tests[i]();\n        fprintf(stderr, \"{{\\\"status\\\":\\\"passed\\\"}}\\n\");\n    }} else {{\n        for (int i = 0; i < n; i++) lsr_tests[i]();\n    }}\n    return 0;\n}}\n",
        p.tests.len()
    );
    out
}

/// A C string literal with every byte outside `[A-Za-z0-9 ]` escaped in octal.
fn c_string(bytes: &[u8]) -> String {
    let mut s = String::from("\"");
    for b in bytes {
        if b.is_ascii_alphanumeric() || *b == b' ' {
            s.push(*b as char);
        } else {
            let _ = write!(s, "\\{b:03o}");
        }
    }
    s.push('"');
    s
}

enum Frame {
    /// What leaving the scope must undo, innermost last.
    Scope(Vec<Owned>),
    Loop {
        label: Option<String>,
        brk: String,
        cont: String,
    },
}

#[derive(Clone)]
enum Owned {
    /// A C variable holding an owned value, dropped on exit.
    Value(String, Ty),
    /// A reservation mark, released on exit, so a jump out of a guarded loop
    /// or a read-scoped function releases what it reserved.
    Release(String),
}

/// What an access to a place must be checked for, when it crosses a handle.
#[derive(Clone, Copy)]
enum Check {
    Read,
    Write { structural: bool },
    Reserve(Resv),
}

/// A lowered expression: C code for its value, and whether that code names an
/// owned temporary registered for drop.
struct Op {
    code: String,
    temp: bool,
}

struct Fx<'a> {
    p: &'a Program,
    types: &'a mut Types,
    locals: &'a [Local],
    /// None inside a test body.
    ret: Option<Ty>,
    out: String,
    frames: Vec<Frame>,
    next: usize,
    /// A failed assertion traps in a program and fails the test in a test.
    main: bool,
    /// The function's read-scoped locals and the mark their scope began at.
    read_scoped: Vec<LocalId>,
    /// The last write check `checked` emitted, repeated before a store so a
    /// reservation the right-hand side established is seen (Pilot checks at
    /// the store as well).
    last_check: Option<String>,
}

impl<'a> Fx<'a> {
    fn new(
        p: &'a Program,
        types: &'a mut Types,
        locals: &'a [Local],
        ret: Option<Ty>,
        main: bool,
    ) -> Self {
        Fx {
            p,
            types,
            locals,
            ret,
            out: String::new(),
            frames: vec![],
            next: 0,
            main,
            read_scoped: vec![],
            last_check: None,
        }
    }

    fn fresh(&mut self, prefix: &str) -> String {
        self.next += 1;
        format!("{prefix}{}", self.next)
    }

    fn local(&self, l: LocalId) -> String {
        format!("l{l}_{}", self.locals[l].name)
    }

    fn signature(&mut self, f: &Function) -> String {
        let params: Vec<_> = f
            .params
            .iter()
            .map(|l| {
                let local = &self.locals[*l];
                let t = self.types.name(&local.ty);
                match local.hold {
                    Hold::Owned => format!("{t} {}", self.local(*l)),
                    Hold::Ref | Hold::MutRef => format!("{t} *{}", self.local(*l)),
                }
            })
            .collect();
        let ret = self.types.name(&f.ret);
        let params = if params.is_empty() {
            "void".into()
        } else {
            params.join(", ")
        };
        format!("static {ret} f_{}({params})", f.name)
    }

    fn function(&mut self, f: &Function, sig: &str) -> String {
        let owned: Vec<_> = f
            .params
            .iter()
            .filter(|l| self.locals[**l].hold == Hold::Owned && !primitive(&self.locals[**l].ty))
            .map(|l| Owned::Value(self.local(*l), self.locals[*l].ty.clone()))
            .collect();
        let ret = self.types.name(&f.ret);
        let _ = writeln!(self.out, "{sig} {{\n{ret} r = {{0}};");
        let mut owned = owned;
        if !f.read_scoped.is_empty() {
            self.read_scoped = f.read_scoped.clone();
            self.out.push_str("uint64_t rs = lsr_mark();\n");
            owned.insert(0, Owned::Release("rs".into()));
        }
        self.frames.push(Frame::Scope(owned));
        self.block_into(&f.body, Some("r"));
        self.pop_scope();
        self.out.push_str("return r;\n}\n");
        std::mem::take(&mut self.out)
    }

    // --- frames -----------------------------------------------------------

    fn register(&mut self, name: &str, ty: &Ty) {
        if primitive(ty) || matches!(ty, Ty::View(_) | Ty::Utf8Error) {
            return;
        }
        for frame in self.frames.iter_mut().rev() {
            if let Frame::Scope(items) = frame {
                items.push(Owned::Value(name.to_string(), ty.clone()));
                return;
            }
        }
    }

    fn drops(&mut self, items: &[Owned]) -> String {
        let mut s = String::new();
        for item in items.iter().rev() {
            match item {
                Owned::Value(name, ty) => s.push_str(&self.types.drop_of(ty, &format!("&{name}"))),
                Owned::Release(mark) => {
                    let _ = write!(s, "lsr_release({mark});");
                }
            }
        }
        s
    }

    fn pop_scope(&mut self) {
        if let Some(Frame::Scope(items)) = self.frames.pop() {
            let drops = self.drops(&items);
            if !drops.is_empty() {
                self.out.push_str(&drops);
                self.out.push('\n');
            }
        }
    }

    /// Drops for every scope above frame `keep` (exclusive), innermost first.
    fn unwind(&mut self, keep: usize) -> String {
        let items: Vec<_> = self.frames[keep..]
            .iter()
            .rev()
            .filter_map(|f| match f {
                Frame::Scope(items) => Some(items.clone()),
                _ => None,
            })
            .collect();
        items.iter().map(|i| self.drops(i)).collect()
    }

    /// Takes ownership of an operand's value: its temporary no longer drops.
    fn consume(&mut self, op: Op) -> String {
        if op.temp {
            for frame in self.frames.iter_mut().rev() {
                if let Frame::Scope(items) = frame {
                    let named = |item: &Owned| matches!(item, Owned::Value(n, _) if *n == op.code);
                    if let Some(i) = items.iter().position(named) {
                        items.remove(i);
                        break;
                    }
                }
            }
        }
        op.code
    }

    fn temp(&mut self, ty: &Ty, init: &str) -> Op {
        let name = self.fresh("x");
        let t = self.types.name(ty);
        let _ = writeln!(self.out, "{t} {name} = {init};");
        self.register(&name, ty);
        Op {
            temp: !primitive(ty) && !matches!(ty, Ty::View(_) | Ty::Utf8Error),
            code: name,
        }
    }

    /// Runs `f` as one statement: its temporaries drop when it ends.
    fn statement(&mut self, f: impl FnOnce(&mut Self)) {
        self.frames.push(Frame::Scope(vec![]));
        f(self);
        self.pop_scope();
    }

    // --- blocks and statements ----------------------------------------------

    fn block_into(&mut self, b: &Block, dest: Option<&str>) {
        self.out.push_str("{\n");
        self.frames.push(Frame::Scope(vec![]));
        for stmt in &b.stmts {
            self.stmt(stmt);
        }
        if let Some(tail) = &b.tail {
            self.statement(|s| {
                let op = s.expr(tail);
                match dest {
                    Some(d) if tail.ty != Ty::Never => {
                        let v = s.consume(op);
                        let _ = writeln!(s.out, "{d} = {v};");
                    }
                    _ => {
                        let _ = writeln!(s.out, "(void){};", op.code);
                    }
                }
            });
        }
        self.pop_scope();
        self.out.push_str("}\n");
    }

    fn stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Let(pat, init) => {
                let mut bound = vec![];
                self.statement(|s| {
                    let op = s.expr(init);
                    let value = s.consume(op);
                    let holder = s.fresh("v");
                    let t = s.types.name(&init.ty);
                    let _ = writeln!(s.out, "{t} {holder} = {value};");
                    s.register(&holder, &init.ty);
                    s.bind(pat, &holder, &init.ty, &mut bound, false);
                });
                for (name, ty) in bound {
                    self.register(&name, &ty);
                }
            }
            Stmt::Assign(place, value, old) => self.statement(|s| {
                let dst = s.checked(place, Check::Write { structural: false });
                let recheck = s.last_check.take();
                // @ref LLP 0007#checked-assignment-places--2026-10-23 — P59
                if let Some(old) = old {
                    let ty = s.types.name(&place.ty);
                    let name = s.local(*old);
                    let _ = writeln!(s.out, "{ty} {name} = {dst};");
                } else if place.proj.iter().any(|p| matches!(p, Proj::Index(_))) {
                    let _ = writeln!(s.out, "(void)(&({dst}));");
                }
                let op = s.expr(value);
                let v = s.consume(op);
                if let Some(line) = recheck {
                    let _ = writeln!(s.out, "{line}");
                }
                let drop = s.types.drop_of(&place.ty, &format!("&({dst})"));
                let _ = writeln!(s.out, "{drop} {dst} = {v};");
            }),
            Stmt::Expr(e) => self.statement(|s| {
                let op = s.expr(e);
                let _ = writeln!(s.out, "(void){};", op.code);
            }),
            Stmt::Assert(e) => self.statement(|s| {
                let op = s.expr(e);
                let fail = if s.main {
                    "lsr_trap(\"E_ASSERT_FAILED\", \"assertion failed\")"
                } else {
                    "lsr_assert_failed()"
                };
                let _ = writeln!(s.out, "if (!({})) {fail};", op.code);
            }),
        }
    }

    /// Declares a pattern's bindings from the value at C lvalue `access`.
    /// Owned bindings move out and zero their source; the caller registers
    /// them once the enclosing statement's temporaries are gone.
    fn bind(
        &mut self,
        pat: &Pat,
        access: &str,
        ty: &Ty,
        bound: &mut Vec<(String, Ty)>,
        copy: bool,
    ) {
        match pat {
            Pat::Bind(l) => {
                let name = self.local(*l);
                let t = self.types.name(ty);
                match self.locals[*l].hold {
                    Hold::Owned if primitive(ty) => {
                        let _ = writeln!(self.out, "{t} {name} = {access};");
                    }
                    Hold::Owned => {
                        if copy {
                            let value = self.types.clone_of(ty, &format!("&({access})"));
                            let _ = writeln!(self.out, "{t} {name} = {value};");
                        } else {
                            let _ = writeln!(
                                self.out,
                                "{t} {name} = {access}; memset(&({access}), 0, sizeof({t}));"
                            );
                        }
                        bound.push((name, ty.clone()));
                    }
                    Hold::Ref | Hold::MutRef => {
                        let _ = writeln!(self.out, "{t} *{name} = &({access});");
                    }
                }
            }
            Pat::Tuple(ps) => {
                let ts = self.p.field_tys(ty);
                for (i, (p, t)) in ps.iter().zip(&ts).enumerate() {
                    self.bind(p, &format!("{access}.f{i}"), t, bound, copy);
                }
            }
            Pat::Variant(v, ps) => {
                let payload = variants(ty, self.p)[*v].clone();
                for (j, (p, t)) in ps.iter().zip(&payload).enumerate() {
                    let field = format!("{access}.u.v{v}.f{j}");
                    let field = if self.p.indirect(ty, t) {
                        format!("(*({field}))")
                    } else {
                        field
                    };
                    self.bind(p, &field, t, bound, copy);
                }
            }
            Pat::Wild | Pat::Int(_) | Pat::Bool(_) | Pat::Str(_) | Pat::Range(..) => {}
        }
    }

    /// The C condition under which `pat` matches the value at `access`.
    fn test(&mut self, pat: &Pat, access: &str, ty: &Ty) -> String {
        match pat {
            Pat::Wild | Pat::Bind(_) => "1".into(),
            Pat::Int(n) => format!("({access} == {})", self.int_lit(*n, ty)),
            Pat::Bool(v) => format!("({access} == {v})"),
            Pat::Str(s) => format!(
                "(({access}).len == {} && (!({access}).len || memcmp(buf_data(&({access})), {}, {}) == 0))",
                s.len(),
                c_string(s.as_bytes()),
                s.len()
            ),
            Pat::Range(lo, hi, inclusive) => format!(
                "({access} >= {} && {access} {} {})",
                self.int_lit(*lo, ty),
                if *inclusive { "<=" } else { "<" },
                self.int_lit(*hi, ty)
            ),
            Pat::Tuple(ps) => {
                let ts = self.p.field_tys(ty);
                let parts: Vec<_> = ps
                    .iter()
                    .zip(&ts)
                    .enumerate()
                    .map(|(i, (p, t))| self.test(p, &format!("{access}.f{i}"), t))
                    .collect();
                format!("({})", parts.join(" && "))
            }
            Pat::Variant(v, ps) => {
                let payload = variants(ty, self.p)[*v].clone();
                let mut parts = vec![format!("{access}.tag == {v}")];
                for (j, (p, t)) in ps.iter().zip(&payload).enumerate() {
                    let field = format!("{access}.u.v{v}.f{j}");
                    let field = if self.p.indirect(ty, t) {
                        format!("(*({field}))")
                    } else {
                        field
                    };
                    parts.push(self.test(p, &field, t));
                }
                format!("({})", parts.join(" && "))
            }
        }
    }

    fn int_lit(&mut self, n: i128, ty: &Ty) -> String {
        let t = self.types.name(ty);
        if n == i64::MIN as i128 {
            "INT64_MIN".into()
        } else if n > i64::MAX as i128 {
            format!("(({t}){n}ULL)")
        } else {
            format!("(({t}){n}LL)")
        }
    }

    /// A C lvalue for the place (each index's base is resolved first), and
    /// each object handle it crosses: the C expression for the handle and the
    /// path after it, outermost first.
    fn access(&mut self, place: &Place) -> (String, Vec<(String, Vec<String>)>) {
        let steps = self.p.steps(&self.locals[place.root].ty, place);
        let mut s = match self.locals[place.root].hold {
            Hold::Owned => self.local(place.root),
            Hold::Ref | Hold::MutRef => format!("(*{})", self.local(place.root)),
        };
        let mut crossings: Vec<(String, Vec<String>)> = vec![];
        for (proj, base) in place.proj.iter().zip(&steps) {
            let elem = match proj {
                Proj::Index(i) => {
                    // Pilot resolves the base before evaluating this index.
                    // In particular, an earlier index's bounds trap first.
                    let _ = writeln!(self.out, "(void)({s});");
                    let index = self.expr(i).code;
                    self.temp(&i.ty, &index).code
                }
                Proj::TupleField(n) => n.to_string(),
            };
            // Each crossing's path runs to the next crossing, the last one's
            // to the end of the place.
            if matches!(base, Ty::Object(_)) {
                crossings.push((s.clone(), vec![elem.clone()]));
            } else if let Some(last) = crossings.last_mut() {
                last.1.push(elem.clone());
            }
            s = match (proj, base) {
                (Proj::Index(_), _) => format!("{s}.ptr[lsr_index({elem}, {s}.len)]"),
                (Proj::TupleField(n), Ty::Object(_)) => format!("({s})->f{n}"),
                (Proj::TupleField(n), _) => format!("{s}.f{n}"),
            };
        }
        (s, crossings)
    }

    /// The lvalue, after the checks Pilot makes on the way: reading each
    /// handle crossed after the first, a read scope's first touch of each
    /// object, and the access itself against the reservations on its path.
    fn checked(&mut self, place: &Place, check: Check) -> String {
        self.last_check = None;
        let (lvalue, crossings) = self.access(place);
        if !self.p.reservations {
            return lvalue;
        }
        let scoped = self.read_scoped.contains(&place.root);
        for (k, (handle, _)) in crossings.iter().enumerate() {
            if k > 0 {
                let (outer, held) = &crossings[k - 1];
                let _ = writeln!(self.out, "lsr_check_read({outer}, {});", path_args(held));
            }
            if scoped {
                let _ = writeln!(self.out, "lsr_touch({handle}, rs);");
            }
        }
        if let Some((handle, path)) = crossings.last() {
            let args = path_args(path);
            let line = match check {
                Check::Read | Check::Reserve(Resv::Read) => {
                    format!("lsr_check_read({handle}, {args});")
                }
                Check::Write { structural } => {
                    format!("lsr_check_write({handle}, {args}, {structural});")
                }
                Check::Reserve(_) => format!("lsr_check_write({handle}, {args}, true);"),
            };
            let _ = writeln!(self.out, "{line}");
            if matches!(check, Check::Write { .. }) {
                self.last_check = Some(line);
            }
            if let Check::Reserve(kind) = check {
                let _ = writeln!(self.out, "lsr_reserve({handle}, {}, {args});", resv(kind));
            }
        }
        lvalue
    }

    /// Freeze the place, including projection checks, before later arguments.
    fn borrow(&mut self, place: &Place, check: Check) -> Op {
        let p = self.checked(place, check);
        let name = self.fresh("p");
        let t = self.types.name(&place.ty);
        let _ = writeln!(self.out, "{t} *{name} = &({p});");
        Op {
            code: name,
            temp: false,
        }
    }

    // --- expressions ----------------------------------------------------------

    fn expr(&mut self, e: &Expr) -> Op {
        let plain = |code: String| Op { code, temp: false };
        match &e.kind {
            ExprKind::Int(n) => plain(self.int_lit(*n, &e.ty)),
            ExprKind::Float(v) => plain(format!("lsr_float_bits(UINT64_C({}))", v.to_bits())),
            ExprKind::Bool(v) => plain(v.to_string()),
            ExprKind::Unit => plain("0".into()),
            ExprKind::Str(s) => {
                let lit = format!(
                    "(lsr_buf){{(uint8_t *){}, {}, 0}}",
                    c_string(s.as_bytes()),
                    s.len()
                );
                self.temp(&e.ty, &lit)
            }
            ExprKind::Bytes(v) => {
                // Static like strings, never inline: a `bytes.view` points at the
                // buffer's storage, and inline storage moves with the struct.
                // @ref LLP 0007#q3-parser-native-performance--2026-10-23 — P51
                let lit = format!("(lsr_buf){{(uint8_t *){}, {}, 0}}", c_string(v), v.len());
                self.temp(&e.ty, &lit)
            }
            ExprKind::Read(place, Use::Copy) => {
                let p = self.checked(place, Check::Read);
                self.temp(&e.ty, &p)
            }
            ExprKind::Read(place, Use::Move) => {
                let p = self.checked(place, Check::Read);
                let op = self.temp(&e.ty, &p);
                let _ = writeln!(self.out, "memset(&({p}), 0, sizeof({}));", op.code);
                op
            }
            ExprKind::Read(place, Use::Clone) => {
                let p = self.checked(place, Check::Read);
                let init = self.types.clone_of(&e.ty, &format!("&({p})"));
                self.temp(&e.ty, &init)
            }
            ExprKind::Borrow(place) => self.borrow(place, Check::Read),
            ExprKind::BorrowMut(place) => self.borrow(place, Check::Write { structural: true }),
            ExprKind::Reserved(kind, inner) => {
                let (ExprKind::Borrow(place) | ExprKind::BorrowMut(place)) = &inner.kind else {
                    unreachable!("a reservation of {:?}", inner.kind)
                };
                self.borrow(place, Check::Reserve(*kind))
            }
            ExprKind::Guard(kind, handle, path, inner) => {
                let h = self.checked(handle, Check::Read);
                let elems: Vec<_> = path
                    .iter()
                    .map(|p| match p {
                        Proj::Index(i) => self.expr(i).code,
                        Proj::TupleField(n) => n.to_string(),
                    })
                    .collect();
                let mark = self.fresh("g");
                let _ = writeln!(
                    self.out,
                    "uint64_t {mark} = lsr_mark();\nlsr_reserve({h}, {}, {});",
                    resv(*kind),
                    path_args(&elems)
                );
                self.frames.push(Frame::Scope(vec![Owned::Release(mark)]));
                let op = self.expr(inner);
                let temp = op.temp;
                let code = self.consume(op);
                self.pop_scope();
                if temp {
                    self.register(&code, &inner.ty);
                }
                Op { code, temp }
            }
            ExprKind::BorrowTemp(value) => {
                let op = self.expr(value);
                let op = if op.temp {
                    op
                } else {
                    let v = op.code;
                    self.temp(&value.ty, &v)
                };
                plain(format!("(&{})", op.code))
            }
            ExprKind::ViewOf(inner) => {
                let p = self.expr(inner).code;
                let t = self.types.name(&e.ty);
                // @ref LLP 0007#string-byte-views-and-substrings--2026-10-23 — P58 pins storage through its place before exposing a pointer
                if inner.ty == Ty::Str {
                    let _ = writeln!(self.out, "if (({p})->cap == UINT64_MAX) own_buf({p});");
                }
                let data = if crate::c_types::is_buf(&inner.ty) {
                    format!("buf_data({p})")
                } else {
                    format!("({p})->ptr")
                };
                self.temp(&e.ty, &format!("({t}){{ {data}, ({p})->len }}"))
            }
            ExprKind::Call(f, args) => {
                let mark = self.reserving(args);
                let args: Vec<_> = args
                    .iter()
                    .map(|a| {
                        let op = self.expr(a);
                        self.consume(op)
                    })
                    .collect();
                let call = format!("f_{}({})", self.p.functions[*f].name, args.join(", "));
                let op = self.temp(&e.ty, &call);
                self.release(mark);
                op
            }
            ExprKind::Builtin(op, args) => {
                let mark = self.reserving(args);
                let op = self.builtin(*op, &e.ty, args);
                self.release(mark);
                op
            }
            ExprKind::Variant(v, payload) => {
                let values: Vec<_> = payload
                    .iter()
                    .map(|x| {
                        let op = self.expr(x);
                        self.consume(op)
                    })
                    .collect();
                let op = self.temp(&e.ty, "{0}");
                let _ = write!(self.out, "{}.tag = {v};", op.code);
                for (j, value) in values.iter().enumerate() {
                    let field = format!("{}.u.v{v}.f{j}", op.code);
                    if self.p.indirect(&e.ty, &payload[j].ty) {
                        let t = self.types.name(&payload[j].ty);
                        let _ = write!(
                            self.out,
                            " {field} = lsr_alloc(sizeof({t})); *{field} = {value};"
                        );
                    } else {
                        let _ = write!(self.out, " {field} = {value};");
                    }
                }
                self.out.push('\n');
                op
            }
            ExprKind::Tuple(xs) => {
                let values: Vec<_> = xs
                    .iter()
                    .map(|x| {
                        let op = self.expr(x);
                        self.consume(op)
                    })
                    .collect();
                if let Ty::Object(_) = e.ty {
                    let cell = self.types.fn_name(&e.ty);
                    let op = self.temp(&e.ty, &format!("lsr_alloc(sizeof({cell}))"));
                    let _ = writeln!(self.out, "{}->rc = 1;", op.code);
                    for (i, value) in values.iter().enumerate() {
                        let _ = writeln!(self.out, "{}->f{i} = {value};", op.code);
                    }
                    return op;
                }
                let op = self.temp(&e.ty, "{0}");
                for (i, value) in values.iter().enumerate() {
                    let _ = writeln!(self.out, "{}.f{i} = {value};", op.code);
                }
                op
            }
            ExprKind::List(xs) => {
                let list = self.temp(&e.ty, "{0}");
                let push = format!("push_{}", self.types.fn_name(&e.ty));
                for x in xs {
                    let op = self.expr(x);
                    let v = self.consume(op);
                    let _ = writeln!(self.out, "{push}(&{}, {v});", list.code);
                }
                list
            }
            ExprKind::Arith(op, k, a, b) => {
                let (a, b) = (self.expr(a).code, self.expr(b).code);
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
                self.temp(&e.ty, &format!("k_{}_{f}({a}, {b})", k.name()))
            }
            ExprKind::FloatArith(op, a, b) => {
                let (a, b) = (self.expr(a).code, self.expr(b).code);
                let code = match op {
                    ArithOp::Rem => format!("fmod({a}, {b})"),
                    _ => {
                        let op = match op {
                            ArithOp::Add => "+",
                            ArithOp::Sub => "-",
                            ArithOp::Mul => "*",
                            ArithOp::Div => "/",
                            _ => unreachable!(),
                        };
                        format!("({a} {op} {b})")
                    }
                };
                self.temp(&Ty::F64, &code)
            }
            ExprKind::FloatNeg(a) => {
                let a = self.expr(a).code;
                self.temp(&Ty::F64, &format!("(-{a})"))
            }
            ExprKind::FloatCast(a) => {
                let a = self.expr(a).code;
                self.temp(&Ty::F64, &format!("((double){a})"))
            }
            ExprKind::Compare(op, a, b) => {
                let operand = a.ty.clone();
                let (a, b) = (self.expr(a).code, self.expr(b).code);
                let code = if primitive(&operand) {
                    let op = match op {
                        CmpOp::Eq => "==",
                        CmpOp::Ne => "!=",
                        CmpOp::Lt => "<",
                        CmpOp::Le => "<=",
                        CmpOp::Gt => ">",
                        CmpOp::Ge => ">=",
                    };
                    format!("({a} {op} {b})")
                } else {
                    match op {
                        CmpOp::Eq => self.types.eq_of(&operand, &a, &b),
                        CmpOp::Ne => format!("!{}", self.types.eq_of(&operand, &a, &b)),
                        _ => {
                            let rel = match op {
                                CmpOp::Lt => "<",
                                CmpOp::Le => "<=",
                                CmpOp::Gt => ">",
                                _ => ">=",
                            };
                            format!("({} {rel} 0)", self.types.cmp_of(&operand, &a, &b))
                        }
                    }
                };
                self.temp(&Ty::Bool, &code)
            }
            ExprKind::And(a, b) | ExprKind::Or(a, b) => {
                let first = self.expr(a).code;
                let result = self.temp(&Ty::Bool, &first);
                let guard = if matches!(e.kind, ExprKind::And(..)) {
                    ""
                } else {
                    "!"
                };
                let _ = writeln!(self.out, "if ({guard}{}) {{", result.code);
                let name = result.code.clone();
                self.statement(|s| {
                    let second = s.expr(b).code;
                    let _ = writeln!(s.out, "{name} = {second};");
                });
                self.out.push_str("}\n");
                result
            }
            ExprKind::Not(a) => {
                let a = self.expr(a).code;
                self.temp(&Ty::Bool, &format!("!{a}"))
            }
            ExprKind::Neg(k, a) => {
                let a = self.expr(a).code;
                self.temp(&e.ty, &format!("k_{}_neg({a})", k.name()))
            }
            ExprKind::Cast(k, a) => {
                let a = self.expr(a).code;
                self.temp(&e.ty, &format!("k_{}_fit((lsr_wide)({a}))", k.name()))
            }
            ExprKind::If(c, then, else_) => {
                let c = self.expr(c).code;
                let result = self.temp(&e.ty, "{0}");
                let dest = (e.ty != Ty::Unit).then(|| result.code.clone());
                let _ = write!(self.out, "if ({c}) ");
                self.block_into(then, dest.as_deref());
                if let Some(f) = else_ {
                    self.out.push_str("else ");
                    self.block_into(f, dest.as_deref());
                }
                result
            }
            ExprKind::Match(scrutinee, arms) => self.match_(e, scrutinee, arms),
            ExprKind::Block(b) => {
                let result = self.temp(&e.ty, "{0}");
                let dest = (e.ty != Ty::Unit).then(|| result.code.clone());
                self.block_into(b, dest.as_deref());
                result
            }
            ExprKind::While(label, c, body) => {
                let (brk, cont) = self.open_loop(label);
                let go = self.fresh("go");
                let _ = writeln!(self.out, "for (;;) {{\nbool {go};\n{{");
                self.statement(|s| {
                    let c = s.expr(c).code;
                    let _ = writeln!(s.out, "{go} = {c};");
                });
                let _ = writeln!(self.out, "}}\nif (!{go}) goto {brk};");
                self.block_into(body, None);
                let _ = writeln!(self.out, "{cont}: ;\n}}\n{brk}: ;");
                self.frames.pop();
                plain("0".into())
            }
            ExprKind::Loop(label, body) => {
                let (brk, cont) = self.open_loop(label);
                self.out.push_str("for (;;) ");
                self.out.push_str("{\n");
                self.block_into(body, None);
                let _ = writeln!(self.out, "{cont}: ;\n}}\n{brk}: ;");
                self.frames.pop();
                plain("0".into())
            }
            ExprKind::ForRange(label, l, lo, hi, inclusive, body) => {
                let (lo, hi) = (self.expr(lo).code, self.expr(hi).code);
                let (brk, cont) = self.open_loop(label);
                let t = self.types.name(&self.locals[*l].ty);
                let i = self.local(*l);
                let last = self.fresh("last");
                let (test, end) = if *inclusive {
                    ("<=", hi.clone())
                } else {
                    ("<", format!("{hi} - 1"))
                };
                let _ = writeln!(
                    self.out,
                    "if ({lo} {test} {hi}) {{\n{t} {last} = {end};\nfor ({t} {i} = {lo};; {i}++) {{"
                );
                self.block_into(body, None);
                let _ = writeln!(
                    self.out,
                    "{cont}: ;\nif ({i} == {last}) break;\n}}\n}}\n{brk}: ;"
                );
                self.frames.pop();
                plain("0".into())
            }
            // An owned source loses each element as the binding moves it out;
            // its buffer drops with the statement.
            ExprKind::ForEach(label, pat, source, _, body) => {
                let elem = match &source.ty {
                    Ty::List(t) | Ty::View(t) => (**t).clone(),
                    Ty::Bytes => Ty::Int(laser_sema::types::IntKind::U8),
                    _ => Ty::Unit,
                };
                let src = self.expr(source).code;
                let (brk, cont) = self.open_loop(label);
                let i = self.fresh("i");
                let _ = writeln!(
                    self.out,
                    "for (uint64_t {i} = 0; {i} < {src}.len; {i}++) {{"
                );
                self.frames.push(Frame::Scope(vec![]));
                let mut bound = vec![];
                let access = if source.ty == Ty::Bytes {
                    format!("buf_data(&{src})[{i}]")
                } else {
                    format!("{src}.ptr[{i}]")
                };
                self.bind(pat, &access, &elem, &mut bound, false);
                for (name, ty) in bound {
                    self.register(&name, &ty);
                }
                self.block_into(body, None);
                self.pop_scope();
                let _ = writeln!(self.out, "{cont}: ;\n}}\n{brk}: ;");
                self.frames.pop();
                plain("0".into())
            }
            ExprKind::Return(value) => {
                let v = value.as_ref().map(|v| {
                    let op = self.expr(v);
                    self.consume(op)
                });
                let unwind = self.unwind(0);
                match (&self.ret, v) {
                    (None, _) => {
                        let _ = writeln!(self.out, "{unwind} return;");
                    }
                    (Some(_), Some(v)) => {
                        let t = self.types.name(&self.ret.clone().unwrap());
                        let rv = self.fresh("rv");
                        let _ = writeln!(self.out, "{{ {t} {rv} = {v}; {unwind} return {rv}; }}");
                    }
                    (Some(_), None) => {
                        let _ = writeln!(self.out, "{unwind} return 0;");
                    }
                }
                plain("0".into())
            }
            ExprKind::Break(label) | ExprKind::Continue(label) => {
                let is_break = matches!(e.kind, ExprKind::Break(_));
                let target = self.frames.iter().rposition(|f| match f {
                    Frame::Loop { label: l, .. } => label.is_none() || l == label,
                    _ => false,
                });
                if let Some(index) = target {
                    let Frame::Loop { brk, cont, .. } = &self.frames[index] else {
                        unreachable!()
                    };
                    let goto = if is_break { brk.clone() } else { cont.clone() };
                    let unwind = self.unwind(index + 1);
                    let _ = writeln!(self.out, "{{ {unwind} goto {goto}; }}");
                }
                plain("0".into())
            }
            ExprKind::Trap(code, message) => {
                let _ = writeln!(self.out, "lsr_trap({code:?}, {message:?});");
                plain("0".into())
            }
            ExprKind::Trapped(code, message, inner) => {
                if let ExprKind::Read(place, _)
                | ExprKind::Borrow(place)
                | ExprKind::BorrowMut(place) = &inner.kind
                {
                    // Resolve the path, including intermediate bounds, but
                    // leave the final access after the conflict check.
                    self.access(place);
                }
                let _ = writeln!(self.out, "lsr_trap({code:?}, {message:?});");
                self.expr(inner)
            }
        }
    }

    /// A reservation mark before a call's arguments, when any is reserved.
    fn reserving(&mut self, args: &[Expr]) -> Option<String> {
        if !args
            .iter()
            .any(|a| matches!(a.kind, ExprKind::Reserved(..)))
        {
            return None;
        }
        let mark = self.fresh("m");
        let _ = writeln!(self.out, "uint64_t {mark} = lsr_mark();");
        // @ref LLP 0007#q3-parser-native--2026-10-23 — ? may return from a later argument
        if let Some(Frame::Scope(items)) = self
            .frames
            .iter_mut()
            .rev()
            .find(|f| matches!(f, Frame::Scope(_)))
        {
            items.push(Owned::Release(mark.clone()));
        }
        Some(mark)
    }

    fn release(&mut self, mark: Option<String>) {
        if let Some(mark) = mark {
            let _ = writeln!(self.out, "lsr_release({mark});");
            for frame in self.frames.iter_mut().rev() {
                if let Frame::Scope(items) = frame {
                    items.retain(|i| !matches!(i, Owned::Release(m) if m == &mark));
                }
            }
        }
    }

    fn open_loop(&mut self, label: &Option<String>) -> (String, String) {
        let brk = self.fresh("brk");
        let cont = self.fresh("cont");
        self.frames.push(Frame::Loop {
            label: label.clone(),
            brk: brk.clone(),
            cont: cont.clone(),
        });
        (brk, cont)
    }

    fn match_(&mut self, e: &Expr, scrutinee: &Expr, arms: &[Arm]) -> Op {
        let ty = scrutinee.ty.clone();
        let op = self.expr(scrutinee);
        let access = if matches!(
            scrutinee.kind,
            ExprKind::Borrow(_) | ExprKind::BorrowTemp(_)
        ) {
            let t = self.types.name(&ty);
            let s = self.fresh("s");
            let _ = writeln!(self.out, "{t} *{s} = {};", op.code);
            format!("(*{s})")
        } else {
            op.code
        };
        let result = self.temp(&e.ty, "{0}");
        let dest = (e.ty != Ty::Unit).then(|| result.code.clone());
        self.out.push_str("do {\n");
        for arm in arms {
            let test = self.test(&arm.pat, &access, &ty);
            let _ = writeln!(self.out, "if ({test}) {{");
            self.frames.push(Frame::Scope(vec![]));
            let mut bound = vec![];
            // @ref LLP 0007#q3-parser-native--2026-10-23 — a failed guard leaves the scrutinee intact
            self.bind(&arm.pat, &access, &ty, &mut bound, arm.guard.is_some());
            for (name, t) in bound {
                self.register(&name, &t);
            }
            if let Some(guard) = &arm.guard {
                let condition = self.fresh("guard");
                let _ = writeln!(self.out, "bool {condition};");
                self.statement(|s| {
                    let value = s.expr(guard).code;
                    let _ = writeln!(s.out, "{condition} = {value};");
                });
                let _ = writeln!(self.out, "if ({condition}) {{");
            }
            let body = &arm.body;
            self.statement(|s| {
                let op = s.expr(body);
                match &dest {
                    Some(d) if body.ty != Ty::Never => {
                        let v = s.consume(op);
                        let _ = writeln!(s.out, "{d} = {v};");
                    }
                    _ => {
                        let _ = writeln!(s.out, "(void){};", op.code);
                    }
                }
            });
            if arm.guard.is_some() {
                let drop = self.unwind(self.frames.len() - 1);
                let _ = writeln!(self.out, "{drop}break;\n}}");
                self.pop_scope();
                self.out.push_str("}\n");
            } else {
                self.pop_scope();
                self.out.push_str("break;\n}\n");
            }
        }
        self.out
            .push_str("lsr_trap(\"E_UNREACHABLE\", \"no match arm applied\");\n} while (0);\n");
        result
    }

    fn builtin(&mut self, op: Builtin, result: &Ty, args: &[Expr]) -> Op {
        let plain = |code: String| Op { code, temp: false };
        match op {
            Builtin::ListEmpty => self.temp(result, "{0}"),
            Builtin::ListLast | Builtin::ListPop => {
                // @ref LLP 0007#q2-lexer-native--2026-10-23 — last clones; pop transfers the payload
                let xs = self.expr(&args[0]).code;
                let Ty::Option(elem) = result else {
                    unreachable!()
                };
                let r = self.temp(result, "{0}");
                let ptr = format!("&({xs})->ptr[({xs})->len - 1]");
                let value = if op == Builtin::ListLast {
                    self.types.clone_of(elem, &ptr)
                } else {
                    format!("*({ptr})")
                };
                let _ = writeln!(
                    self.out,
                    "if (({xs})->len) {{ {r}.tag = 1; {r}.u.v1.f0 = {value};",
                    r = r.code
                );
                if op == Builtin::ListPop {
                    let _ = writeln!(
                        self.out,
                        "memset({ptr}, 0, sizeof(*({ptr}))); ({xs})->len--;"
                    );
                }
                self.out.push_str("}\n");
                r
            }
            Builtin::ListPush => {
                let list = self.expr(&args[0]).code;
                let item = self.expr(&args[1]);
                let item = self.consume(item);
                let f = self.types.fn_name(&args[0].ty);
                let _ = writeln!(self.out, "push_{f}({list}, {item});");
                plain("0".into())
            }
            Builtin::ListExtend => {
                let xs = self.expr(&args[0]).code;
                let other = format!("(&{})", self.expr(&args[1]).code);
                let Ty::List(elem) = &args[0].ty else {
                    unreachable!()
                };
                // @ref LLP 0007#q3-parser-native-performance--2026-10-23 — P52: extend consumes its source, including its elements
                let elem = self.types.name(elem);
                let _ = writeln!(
                    self.out,
                    "({xs})->ptr = lsr_grow(({xs})->ptr, &({xs})->cap, ({xs})->len + ({other})->len, sizeof({elem}));\nif (({other})->len) memcpy(({xs})->ptr + ({xs})->len, ({other})->ptr, ({other})->len * sizeof({elem}));\n({xs})->len += ({other})->len; ({other})->len = 0;"
                );
                plain("0".into())
            }
            Builtin::ListJoin => {
                let xs = self.expr(&args[0]).code;
                let sep = self.expr(&args[1]).code;
                self.temp(
                    result,
                    &format!("lsr_join(({xs})->ptr, ({xs})->len, {sep})"),
                )
            }
            Builtin::ListSlice => {
                let xs = self.expr(&args[0]).code;
                let start = self.expr(&args[1]).code;
                let end = self.expr(&args[2]).code;
                let _ = writeln!(self.out, "lsr_slice_bounds({start}, {end}, ({xs})->len);");
                let Ty::List(elem) = result else {
                    unreachable!()
                };
                let list = self.temp(result, "{0}");
                let push = format!("push_{}", self.types.fn_name(result));
                let i = self.fresh("i");
                let item = self.types.clone_of(elem, &format!("&({xs})->ptr[{i}]"));
                let _ = writeln!(
                    self.out,
                    "for (uint64_t {i} = {start}; {i} < {end}; {i}++) {push}(&{}, {item});",
                    list.code
                );
                list
            }
            Builtin::Len => {
                let x = self.expr(&args[0]).code;
                let len = if matches!(args[0].ty, Ty::View(_)) && !is_ref(&args[0]) {
                    format!("({x}).len")
                } else {
                    format!("({x})->len")
                };
                self.temp(result, &len)
            }
            Builtin::ViewToList => {
                let v = self.expr(&args[0]).code;
                if crate::c_types::is_buf(result) {
                    return self.temp(
                        result,
                        &format!("copy_buf(&(lsr_buf){{ .ptr = ({v}).ptr, .len = ({v}).len }})"),
                    );
                }
                let Ty::List(elem) = result else {
                    unreachable!("a list of {result:?}")
                };
                let list = self.temp(result, "{0}");
                let push = format!("push_{}", self.types.fn_name(result));
                let i = self.fresh("i");
                let item = self.types.clone_of(elem, &format!("&({v}).ptr[{i}]"));
                let _ = writeln!(
                    self.out,
                    "for (uint64_t {i} = 0; {i} < ({v}).len; {i}++) {push}(&{}, {item});",
                    list.code
                );
                list
            }
            Builtin::StrStripPrefix | Builtin::StrStripSuffix => {
                let text = self.expr(&args[0]).code;
                let pattern = self.expr(&args[1]).code;
                let r = self.temp(result, "{0}");
                let suffix = op == Builtin::StrStripSuffix;
                let offset = if suffix {
                    format!("({text})->len - ({pattern})->len")
                } else {
                    "0".into()
                };
                let (start, end) = if suffix {
                    ("0".into(), offset.clone())
                } else {
                    (format!("({pattern})->len"), format!("({text})->len"))
                };
                let _ = writeln!(
                    self.out,
                    "if (({pattern})->len <= ({text})->len && (({pattern})->len == 0 || memcmp(buf_data({text}) + ({offset}), buf_data({pattern}), (size_t)({pattern})->len) == 0)) {{ {r}.tag = 1; {r}.u.v1.f0 = lsr_substring({text}, {start}, {end}); }}",
                    r = r.code
                );
                r
            }
            Builtin::StrSlice => {
                let text = self.expr(&args[0]).code;
                let start = self.expr(&args[1]).code;
                let end = self.expr(&args[2]).code;
                let r = self.temp(result, "{0}");
                let _ = writeln!(
                    self.out,
                    "if (!lsr_str_boundary({text}, {start}) || {start} > {end}) {{ {r}.tag = 1; {r}.u.v1.f0.offset = {start}; }} else if (!lsr_str_boundary({text}, {end})) {{ {r}.tag = 1; {r}.u.v1.f0.offset = {end}; }} else {{ {r}.u.v0.f0 = lsr_substring({text}, {start}, {end}); }}",
                    r = r.code
                );
                r
            }
            Builtin::StrBytes | Builtin::BytesToList => {
                let x = self.expr(&args[0]).code;
                self.temp(result, &format!("copy_buf({x})"))
            }
            Builtin::BytesFromList => {
                let x = self.expr(&args[0]);
                let x = self.consume(x);
                self.temp(result, &x)
            }
            Builtin::StrFromUtf8 => {
                let x = self.expr(&args[0]);
                let x = self.consume(x);
                let bytes = self.fresh("b");
                let bad = self.fresh("bad");
                let r = self.temp(result, "{0}");
                let _ = writeln!(
                    self.out,
                    "{{ lsr_buf {bytes} = {x}; uint64_t {bad}; if (lsr_utf8(buf_data(&{bytes}), {bytes}.len, &{bad})) {{ lsr_compact_string(&{bytes}); {r}.tag = 0; {r}.u.v0.f0 = {bytes}; }} else {{ drop_buf(&{bytes}); {r}.tag = 1; {r}.u.v1.f0.offset = {bad}; }} }}",
                    r = r.code
                );
                r
            }
            Builtin::IsNone | Builtin::IsSome => {
                let x = self.expr(&args[0]).code;
                let tag = if op == Builtin::IsNone { 0 } else { 1 };
                self.temp(&Ty::Bool, &format!("(({x})->tag == {tag})"))
            }
            Builtin::Clone => {
                let x = self.expr(&args[0]).code;
                let init = self.types.clone_of(result, &x);
                self.temp(result, &init)
            }
            Builtin::EnvGet => {
                self.expr(&args[0]);
                let key = self.expr(&args[1]).code;
                let r = self.temp(result, "{0}");
                let _ = writeln!(
                    self.out,
                    "{r}.tag = lsr_env_get({key}, &{r}.u.v1.f0);",
                    r = r.code
                );
                r
            }
            Builtin::FsReadDir | Builtin::DirRead => {
                let a: Vec<_> = args.iter().map(|x| self.expr(x).code).collect();
                let call = if op == Builtin::FsReadDir {
                    format!("lsr_read_dir({})", a[1])
                } else {
                    format!("lsr_dir_read({}, {})", a[0], a[1])
                };
                let field = if op == Builtin::FsReadDir {
                    "dir"
                } else {
                    "value"
                };
                let h = self.fresh("host");
                let r = self.temp(result, "{0}");
                let _ = writeln!(
                    self.out,
                    "{{ lsr_host_result {h} = {call}; if ({h}.error < 0) {r}.u.v0.f0 = {h}.{field}; else {{ {r}.tag = 1; {r}.u.v1.f0.tag = (uint32_t){h}.error; {r}.u.v1.f0.u.v5.f0 = {h}.message; }} }}",
                    r = r.code
                );
                r
            }
            Builtin::Print => {
                self.expr(&args[0]);
                let text = self.expr(&args[1]).code;
                let _ = writeln!(
                    self.out,
                    "fwrite(buf_data({text}), 1, (size_t)({text})->len, stdout);"
                );
                plain("0".into())
            }
            Builtin::NumberFromInt => {
                let x = self.expr(&args[0]).code;
                let r = self.temp(result, "{0}");
                let _ = writeln!(self.out, "{}.f0 = lsr_signed_text((long long){x});", r.code);
                r
            }
            Builtin::NumberToFloat => {
                let x = self.expr(&args[0]).code;
                self.temp(result, &format!("lsr_number_float(&({x})->f0)"))
            }
            Builtin::JsonPrint => {
                let value = self.expr(&args[0]).code;
                let out = self.expr(&args[1]).code;
                // Pilot constructs the text before extending the destination.
                let text = self.temp(&Ty::Bytes, "{0}");
                let _ = writeln!(
                    self.out,
                    "lsr_json_print({value}, &{text}); if (!({out})->len) {{ drop_buf({out}); *({out}) = {text}; memset(&{text}, 0, sizeof {text}); }} else append_buf({out}, {text}.ptr, {text}.len);",
                    text = text.code
                );
                plain("0".into())
            }
            Builtin::FloatIsNan => {
                let x = self.expr(&args[0]).code;
                self.temp(result, &format!("isnan({x})"))
            }
            Builtin::FloatToString => {
                let x = self.expr(&args[0]).code;
                self.temp(result, &format!("lsr_float_text({x})"))
            }
            Builtin::IntToString => {
                let x = self.expr(&args[0]).code;
                let signed = matches!(&args[0].ty, Ty::Int(k) if k.is_signed());
                let init = if signed {
                    format!("lsr_signed_text((long long)({x}))")
                } else {
                    format!("lsr_unsigned_text((unsigned long long)({x}))")
                };
                self.temp(result, &init)
            }
            Builtin::StrStartsWith | Builtin::StrEndsWith => {
                let (a, b) = (self.expr(&args[0]).code, self.expr(&args[1]).code);
                self.temp(
                    result,
                    &format!("lsr_str_affix({a}, {b}, {})", op == Builtin::StrEndsWith),
                )
            }
            Builtin::StrRepeat => {
                let (a, n) = (self.expr(&args[0]).code, self.expr(&args[1]).code);
                self.temp(result, &format!("lsr_str_repeat({a}, {n})"))
            }
            Builtin::StrSplit => {
                let (a, b) = (self.expr(&args[0]).code, self.expr(&args[1]).code);
                let list = self.temp(result, "{0}");
                let push = self.types.fn_name(result);
                let cursor = self.fresh("cursor");
                let piece = self.fresh("piece");
                let _ = writeln!(
                    self.out,
                    "{{ uint64_t {cursor} = 0; lsr_buf {piece}; while (lsr_split_next({a}, {b}, &{cursor}, &{piece})) push_{push}(&{}, {piece}); }}",
                    list.code
                );
                list
            }
            Builtin::StrConcat => {
                let (a, b) = (self.expr(&args[0]).code, self.expr(&args[1]).code);
                self.temp(result, &format!("lsr_concat({a}, {b})"))
            }
            Builtin::StrAppend => {
                let a = self.expr(&args[0]);
                let a = self.consume(a);
                let b = self.expr(&args[1]).code;
                self.temp(result, &format!("lsr_concat_owned({a}, {b})"))
            }
            Builtin::IntTryFrom(k) => {
                let x = self.expr(&args[0]).code;
                let r = self.temp(result, "{0}");
                let _ = writeln!(
                    self.out,
                    "{r}.tag = k_{}_try_from{}({x}, &{r}.u.v1.f0);",
                    k.name(),
                    if args[0].ty == Ty::F64 { "_float" } else { "" },
                    r = r.code
                );
                r
            }
            Builtin::Int(op) => {
                let Ty::Int(k) = &args[0].ty else {
                    unreachable!("integer method on {:?}", args[0].ty)
                };
                let a: Vec<_> = args.iter().map(|x| self.expr(x).code).collect();
                let f = format!("k_{}_{}", k.name(), op.name());
                if op.checked() {
                    let r = self.temp(result, "{0}");
                    let _ = writeln!(
                        self.out,
                        "{r}.tag = {f}({}, &{r}.u.v1.f0);",
                        a.join(", "),
                        r = r.code
                    );
                    r
                } else {
                    self.temp(result, &format!("{f}({})", a.join(", ")))
                }
            }
        }
    }
}

/// A path inside an object as runtime arguments: a pointer and a length.
fn path_args(path: &[String]) -> String {
    if path.is_empty() {
        "0, 0".into()
    } else {
        format!("(uint64_t[]){{{}}}, {}", path.join(", "), path.len())
    }
}

fn resv(kind: Resv) -> &'static str {
    match kind {
        Resv::Read => "LSR_READ",
        Resv::Exclusive => "LSR_EXCLUSIVE",
        Resv::Iteration => "LSR_ITERATION",
    }
}

fn is_ref(e: &Expr) -> bool {
    matches!(
        e.kind,
        ExprKind::Borrow(_) | ExprKind::BorrowTemp(_) | ExprKind::BorrowMut(_)
    )
}

/// JSON's recursive value uses the same generated nominal enum and list types.
fn emit_json(p: &Program, types: &mut Types) -> String {
    let Some(index) = p.enums.iter().position(|e| e.name == "prelude_Value") else {
        return String::new();
    };
    let t = types.name(&Ty::Enum(index));
    format!(
        r#"
static void lsr_json_print({t} *v, lsr_buf *out) {{
    switch (v->tag) {{
    case 0: lsr_json_raw(out, "null", 4); break;
    case 1: if (v->u.v1.f0) lsr_json_raw(out, "true", 4); else lsr_json_raw(out, "false", 5); break;
    case 2: {{
        lsr_buf *n = &v->u.v2.f0.f0;
        lsr_number_validate(n);
        lsr_json_raw(out, (const char *)buf_data(n), n->len);
        break;
    }}
    case 3: lsr_json_quote(out, &v->u.v3.f0); break;
    case 4:
        push_buf(out, '[');
        for (uint64_t i = 0; i < v->u.v4.f0.len; i++) {{
            if (i) push_buf(out, ',');
            lsr_json_print(&v->u.v4.f0.ptr[i], out);
        }}
        push_buf(out, ']'); break;
    case 5:
        push_buf(out, '{{');
        for (uint64_t i = 0; i < v->u.v5.f0.len; i++) {{
            if (i) push_buf(out, ',');
            lsr_json_quote(out, &v->u.v5.f0.ptr[i].f0);
            push_buf(out, ':');
            lsr_json_print(&v->u.v5.f0.ptr[i].f1, out);
        }}
        push_buf(out, '}}'); break;
    }}
}}
"#
    )
}
