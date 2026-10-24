//! C representations for the C emitter: one struct per distinct IR type, with
//! generated clone, drop, equality, and ordering. Every all-zero value is a
//! valid empty value that drops as a no-op, which is what makes moving out of
//! a place (copy, then zero the source) safe without drop flags.

use crate::ir::{Program, Ty};
use laser_sema::types::IntKind;
use std::{collections::HashMap, fmt::Write};

/// The canonical key: `string`, `bytes`, and `List<u8>` are one byte buffer.
fn canon(t: &Ty) -> Ty {
    match t {
        Ty::Str | Ty::Bytes => Ty::List(Box::new(Ty::Int(IntKind::U8))),
        Ty::Never | Ty::Console | Ty::Env | Ty::Fs => Ty::Unit,
        Ty::Caps => Ty::Args,
        other => other.clone(),
    }
}

pub fn is_buf(t: &Ty) -> bool {
    canon(t) == Ty::List(Box::new(Ty::Int(IntKind::U8)))
}

/// Values the C emitter copies bit for bit and never drops.
pub fn primitive(t: &Ty) -> bool {
    matches!(
        t,
        Ty::Unit
            | Ty::Never
            | Ty::Caps
            | Ty::Console
            | Ty::Env
            | Ty::Args
            | Ty::Fs
            | Ty::Bool
            | Ty::Int(_)
            | Ty::F64
    )
}

pub fn int(k: IntKind) -> &'static str {
    match k {
        IntKind::I8 => "int8_t",
        IntKind::I16 => "int16_t",
        IntKind::I32 => "int32_t",
        IntKind::I64 | IntKind::I53 => "int64_t",
        IntKind::U8 => "uint8_t",
        IntKind::U16 => "uint16_t",
        IntKind::U32 => "uint32_t",
        IntKind::U64 | IntKind::Size => "uint64_t",
    }
}

#[derive(Default)]
pub struct Types {
    ids: HashMap<Ty, usize>,
    order: Vec<Ty>,
}

impl Types {
    /// The C type name, registering the type and its components.
    pub fn name(&mut self, t: &Ty) -> String {
        let t = canon(t);
        match &t {
            Ty::Unit | Ty::Never => return "uint8_t".into(),
            Ty::Bool => return "bool".into(),
            Ty::Int(k) => return int(*k).into(),
            Ty::F64 => return "double".into(),
            Ty::Dir => return "lsr_dir*".into(),
            Ty::ReadFile => return "lsr_read_file*".into(),
            Ty::Args => return "lsr_args".into(),
            _ if is_buf(&t) => return "lsr_buf".into(),
            _ => {}
        }
        // An object handle is a pointer to its cell; zero is no object.
        let pointer = if matches!(t, Ty::Object(_)) { "*" } else { "" };
        if let Some(id) = self.ids.get(&t) {
            return format!("t{id}{pointer}");
        }
        let id = self.order.len();
        self.ids.insert(t.clone(), id);
        self.order.push(t.clone());
        for part in parts(&t, None) {
            self.name(&part);
        }
        format!("t{id}{pointer}")
    }

    /// Registers every component of the user enums, then emits declarations
    /// and definitions for every registered type.
    pub fn emit(&mut self, p: &Program) -> String {
        for (i, r) in p.records.iter().enumerate() {
            self.name(&if r.object {
                Ty::Object(i)
            } else {
                Ty::Record(i)
            });
        }
        for i in 0..p.enums.len() {
            self.name(&Ty::Enum(i));
            for (_, payload) in &p.enums[i].variants {
                for t in payload {
                    self.name(t);
                }
            }
        }
        // Registration can continue while emitting; settle the set first.
        let mut seen = 0;
        while seen < self.order.len() {
            let t = self.order[seen].clone();
            for part in parts(&t, Some(p)) {
                self.name(&part);
            }
            seen += 1;
        }
        let mut out = String::new();
        for id in 0..self.order.len() {
            let _ = writeln!(out, "typedef struct t{id} t{id};");
        }
        let mut done = vec![false; self.order.len()];
        for id in 0..self.order.len() {
            self.body(p, id, &mut done, &mut out);
        }
        for id in 0..self.order.len() {
            let n = format!("t{id}");
            let v = self.value_type(id);
            let _ = writeln!(
                out,
                "static void drop_{n}({v} *x);\nstatic {v} clone_{n}({v} *x);\nstatic bool eq_{n}({v} *a, {v} *b);\nstatic int cmp_{n}({v} *a, {v} *b);"
            );
        }
        for id in 0..self.order.len() {
            self.functions(p, id, &mut out);
        }
        out
    }

    /// Struct bodies, components held by value first.
    fn body(&mut self, p: &Program, id: usize, done: &mut Vec<bool>, out: &mut String) {
        if done[id] {
            return;
        }
        done[id] = true;
        let t = self.order[id].clone();
        if !matches!(t, Ty::List(_) | Ty::View(_)) {
            // Lists, views, and object handles hold their parts by pointer,
            // which needs only the typedef.
            for part in parts(&t, Some(p))
                .iter()
                .filter(|part| !matches!(part, Ty::Object(_)) && !p.indirect(&t, part))
            {
                if let Some(&dep) = self.ids.get(&canon(part)) {
                    self.body(p, dep, done, out);
                }
            }
        }
        let n = format!("t{id}");
        let mut s = format!("struct {n} {{\n");
        match &t {
            Ty::List(e) => {
                let e = self.name(e);
                let _ = writeln!(s, "    {e} *ptr;\n    uint64_t len;\n    uint64_t cap;");
            }
            Ty::View(e) => {
                let e = self.name(e);
                let _ = writeln!(s, "    {e} *ptr;\n    uint64_t len;");
            }
            Ty::Tuple(_) | Ty::Record(_) | Ty::Object(_) => {
                if matches!(t, Ty::Object(_)) {
                    s.push_str("    uint64_t rc;\n");
                }
                for (i, t) in p.field_tys(&t).iter().enumerate() {
                    let t = self.name(t);
                    let _ = writeln!(s, "    {t} f{i};");
                }
            }
            Ty::Utf8Error => s.push_str("    uint64_t offset;\n"),
            _ => {
                s.push_str("    uint32_t tag;\n");
                let variants = variants(&t, p);
                if variants.iter().any(|v| !v.is_empty()) {
                    s.push_str("    union {\n");
                    for (i, payload) in variants.iter().enumerate() {
                        if payload.is_empty() {
                            continue;
                        }
                        s.push_str("        struct {");
                        for (j, t) in payload.iter().enumerate() {
                            let indirect = p.indirect(&self.order[id], t);
                            let t = self.name(t);
                            let _ = write!(s, " {t}{} f{j};", if indirect { "*" } else { "" });
                        }
                        let _ = writeln!(s, " }} v{i};");
                    }
                    s.push_str("    } u;\n");
                }
            }
        }
        s.push_str("};\n");
        out.push_str(&s);
    }

    /// What a value of registered type `id` is in C: the struct, or a
    /// pointer to an object's cell.
    fn value_type(&self, id: usize) -> String {
        match self.order[id] {
            Ty::Object(_) => format!("t{id}*"),
            _ => format!("t{id}"),
        }
    }

    fn functions(&mut self, p: &Program, id: usize, out: &mut String) {
        let t = self.order[id].clone();
        let n = format!("t{id}");
        if let Ty::Object(_) = t {
            // The cell drops its fields when the last handle goes; equality
            // and order are the cell's identity.
            let mut fields = String::new();
            for (i, f) in p.field_tys(&t).iter().enumerate() {
                let _ = write!(fields, " {}", self.drop_of(f, &format!("&o->f{i}")));
            }
            let _ = writeln!(
                out,
                "static void drop_{n}({n} **x) {{\n    {n} *o = *x;\n    if (o && --o->rc == 0) {{{fields} free(o); }}\n}}\nstatic {n} *clone_{n}({n} **x) {{\n    if (*x) (*x)->rc++;\n    return *x;\n}}\nstatic bool eq_{n}({n} **a, {n} **b) {{ return *a == *b; }}\nstatic int cmp_{n}({n} **a, {n} **b) {{ return lsr_cmp((uintptr_t)*a, (uintptr_t)*b); }}"
            );
            return;
        }
        let (mut drop, mut clone, mut eq, mut cmp) =
            (String::new(), String::new(), String::new(), String::new());
        match &t {
            Ty::List(e) => {
                let en = self.name(e);
                let _ = write!(
                    drop,
                    "for (uint64_t i = 0; i < x->len; i++) {{ {} }}\n    free(x->ptr);",
                    self.drop_of(e, "&x->ptr[i]")
                );
                let _ = write!(
                    clone,
                    "r.ptr = lsr_alloc((size_t)(x->len ? x->len : 1) * sizeof({en}));\n    r.len = r.cap = x->len;\n    for (uint64_t i = 0; i < x->len; i++) r.ptr[i] = {};",
                    self.clone_of(e, "&x->ptr[i]")
                );
                let _ = write!(
                    eq,
                    "if (a->len != b->len) return false;\n    for (uint64_t i = 0; i < a->len; i++) if (!{}) return false;\n    return true;",
                    self.eq_of(e, "&a->ptr[i]", "&b->ptr[i]")
                );
                let _ = write!(
                    cmp,
                    "uint64_t n = a->len < b->len ? a->len : b->len;\n    for (uint64_t i = 0; i < n; i++) {{ int c = {}; if (c) return c; }}\n    return lsr_cmp(a->len, b->len);",
                    self.cmp_of(e, "&a->ptr[i]", "&b->ptr[i]")
                );
                // @ref LLP 0007#q3-parser-native-performance--2026-10-23 — P55: common record-field lists need five to seven slots
                let _ = writeln!(
                    out,
                    "__attribute__((unused)) static void push_{n}({n} *l, {en} v) {{\n    l->ptr = lsr_grow(l->ptr, &l->cap, l->len ? l->len + 1 : 8, sizeof({en}));\n    l->ptr[l->len++] = v;\n}}"
                );
            }
            Ty::View(_) | Ty::Utf8Error => {
                clone.push_str("r = *x;");
                let field = if matches!(t, Ty::View(_)) {
                    "len"
                } else {
                    "offset"
                };
                let _ = write!(eq, "return a->{field} == b->{field};");
                let _ = write!(cmp, "return lsr_cmp(a->{field}, b->{field});");
            }
            Ty::Tuple(_) | Ty::Record(_) => {
                for (i, f) in p.field_tys(&t).iter().enumerate() {
                    let (a, b) = (format!("&a->f{i}"), format!("&b->f{i}"));
                    let _ = write!(drop, "{} ", self.drop_of(f, &format!("&x->f{i}")));
                    let _ = write!(
                        clone,
                        "r.f{i} = {}; ",
                        self.clone_of(f, &format!("&x->f{i}"))
                    );
                    let _ = write!(eq, "if (!{}) return false; ", self.eq_of(f, &a, &b));
                    let _ = write!(
                        cmp,
                        "{{ int c = {}; if (c) return c; }} ",
                        self.cmp_of(f, &a, &b)
                    );
                }
                eq.push_str("return true;");
                cmp.push_str("return 0;");
            }
            _ => {
                drop.push_str("switch (x->tag) {");
                clone.push_str("r.tag = x->tag;\n    switch (x->tag) {");
                eq.push_str("if (a->tag != b->tag) return false;\n    switch (a->tag) {");
                cmp.push_str(
                    "if (a->tag != b->tag) return lsr_cmp(a->tag, b->tag);\n    switch (a->tag) {",
                );
                for (v, payload) in variants(&t, p).iter().enumerate() {
                    if payload.is_empty() {
                        continue;
                    }
                    let _ = write!(drop, " case {v}:");
                    let _ = write!(clone, " case {v}:");
                    let _ = write!(eq, " case {v}:");
                    let _ = write!(cmp, " case {v}:");
                    for (j, f) in payload.iter().enumerate() {
                        let field = format!("u.v{v}.f{j}");
                        if p.indirect(&t, f) {
                            let n = self.name(f);
                            let _ = write!(
                                drop,
                                " if (x->{field}) {{ {} free(x->{field}); }}",
                                self.drop_of(f, &format!("x->{field}"))
                            );
                            let _ = write!(
                                clone,
                                " if (x->{field}) {{ r.{field} = lsr_alloc(sizeof({n})); *r.{field} = {}; }}",
                                self.clone_of(f, &format!("x->{field}"))
                            );
                            let _ = write!(
                                eq,
                                " if (!{}) return false;",
                                self.eq_of(f, &format!("a->{field}"), &format!("b->{field}"))
                            );
                            let _ = write!(
                                cmp,
                                " {{ int c = {}; if (c) return c; }}",
                                self.cmp_of(f, &format!("a->{field}"), &format!("b->{field}"))
                            );
                            continue;
                        }
                        let (a, b) = (format!("&a->{field}"), format!("&b->{field}"));
                        let _ = write!(drop, " {}", self.drop_of(f, &format!("&x->{field}")));
                        let _ = write!(
                            clone,
                            " r.{field} = {};",
                            self.clone_of(f, &format!("&x->{field}"))
                        );
                        let _ = write!(eq, " if (!{}) return false;", self.eq_of(f, &a, &b));
                        let _ = write!(
                            cmp,
                            " {{ int c = {}; if (c) return c; }}",
                            self.cmp_of(f, &a, &b)
                        );
                    }
                    drop.push_str(" break;");
                    clone.push_str(" break;");
                    eq.push_str(" break;");
                    cmp.push_str(" break;");
                }
                drop.push_str(" default: break; }");
                clone.push_str(" default: break; }");
                eq.push_str(" default: break; }\n    return true;");
                cmp.push_str(" default: break; }\n    return 0;");
            }
        }
        let _ = writeln!(
            out,
            "static void drop_{n}({n} *x) {{\n    (void)x;\n    {drop}\n}}\nstatic {n} clone_{n}({n} *x) {{\n    {n} r = {{0}};\n    {clone}\n    return r;\n}}\nstatic bool eq_{n}({n} *a, {n} *b) {{\n    {eq}\n}}\nstatic int cmp_{n}({n} *a, {n} *b) {{\n    {cmp}\n}}"
        );
    }

    pub fn drop_of(&mut self, t: &Ty, ptr: &str) -> String {
        if primitive(t) {
            return String::new();
        }
        format!("drop_{}({ptr});", self.fn_name(t))
    }

    pub fn clone_of(&mut self, t: &Ty, ptr: &str) -> String {
        if primitive(t) {
            return format!("(*({ptr}))");
        }
        format!("clone_{}({ptr})", self.fn_name(t))
    }

    pub fn eq_of(&mut self, t: &Ty, a: &str, b: &str) -> String {
        // Opaque authorities have no observable value comparison. Their C
        // representation carries argv, so C's scalar operators cannot apply.
        if matches!(t, Ty::Caps | Ty::Args) {
            return "true".into();
        }
        if primitive(t) {
            return format!("(*({a}) == *({b}))");
        }
        format!("eq_{}({a}, {b})", self.fn_name(t))
    }

    pub fn cmp_of(&mut self, t: &Ty, a: &str, b: &str) -> String {
        if matches!(t, Ty::Caps | Ty::Args) {
            return "0".into();
        }
        if primitive(t) {
            return format!("lsr_cmp(*({a}), *({b}))");
        }
        format!("cmp_{}({a}, {b})", self.fn_name(t))
    }

    /// The suffix of a type's generated functions: `buf` or `tN`.
    pub fn fn_name(&mut self, t: &Ty) -> String {
        let name = self.name(t);
        if name == "lsr_buf" {
            "buf".into()
        } else {
            name.trim_end_matches('*').into()
        }
    }
}

/// Payload types per variant, for enums and the prelude's Option and Result.
pub fn variants(t: &Ty, p: &Program) -> Vec<Vec<Ty>> {
    match t {
        Ty::Option(x) => vec![vec![], vec![(**x).clone()]],
        Ty::Result(x, e) => vec![vec![(**x).clone()], vec![(**e).clone()]],
        Ty::Enum(i) => p.enums[*i]
            .variants
            .iter()
            .map(|(_, v)| v.clone())
            .collect(),
        _ => vec![],
    }
}

/// Component types; user enums need the program to name their payloads.
fn parts(t: &Ty, p: Option<&Program>) -> Vec<Ty> {
    match t {
        Ty::List(e) | Ty::View(e) | Ty::Option(e) => vec![(**e).clone()],
        Ty::Result(x, e) => vec![(**x).clone(), (**e).clone()],
        Ty::Tuple(ts) => ts.clone(),
        Ty::Record(_) | Ty::Object(_) => p.map(|p| p.field_tys(t)).unwrap_or_default(),
        Ty::Enum(_) => p
            .map(|p| variants(t, p).into_iter().flatten().collect())
            .unwrap_or_default(),
        _ => vec![],
    }
}
