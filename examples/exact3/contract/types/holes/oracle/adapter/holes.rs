//! Expected types and visible names for development holes.
use crate::{
    ho::{k, text},
    ho_input as io, infer, payload, Ref, Scope, Sink, Ty, TypeError, Types,
};
use contract_syntax::ast::vnext::{MatchPattern, OutcomeSubject};
use contract_syntax::{BinOp, Component, Expr, File, Node, Span, Stmt, TemplatePart, UnOp};

/// Structured metadata attached to a typed hole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HoleInfo {
    /// Syntactic slot in which the hole occurred.
    pub context: String,
    /// Expected type or slot label.
    pub expected: String,
    /// Visible names and displayed types, innermost first.
    pub in_scope: Vec<(String, String)>,
    /// Bindings that can replace this hole in order.
    pub candidates: Vec<String>,
}

impl HoleInfo {
    /// Write a canonical typed-hole diagnostic.
    pub fn format_message(&self) -> String {
        let t = io::message(&self.candidates, &self.in_scope);
        text(
            k::ct_holes_format,
            &t.p,
            &self.context,
            &self.expected,
            &t.a,
            "",
        )
        .1
    }
    /// Parse a typed-hole message into structured fields.
    pub fn from_message(msg: &str) -> Option<Self> {
        let (code, v) = crate::ho::ask(k::ct_holes_parse, &[], msg.as_bytes(), "", "", &[]);
        if code == 0 {
            return None;
        }
        let mut s = v.as_slice();
        fn field(s: &mut &[u8]) -> String {
            let n = u32::from_le_bytes(s[..4].try_into().unwrap()) as usize;
            let result = String::from_utf8(s[4..4 + n].to_vec()).unwrap();
            *s = &s[4 + n..];
            result
        }
        let context = field(&mut s);
        let expected = field(&mut s);
        let mut candidates = vec![];
        while !s.starts_with(&[255; 4]) {
            candidates.push(field(&mut s))
        }
        s = &s[4..];
        let mut in_scope = vec![];
        while !s.is_empty() {
            in_scope.push((field(&mut s), field(&mut s)))
        }
        Some(Self {
            context,
            expected,
            in_scope,
            candidates,
        })
    }
}

#[derive(Clone, Debug)]
pub(crate) enum Expected {
    Any,
    Ty(Ty),
    ViewNode,
    StyleValue,
    NumericOrString,
    ListOf,
    OptionOf,
    ActionFor {
        event: String,
        control: Option<String>,
    },
}
include!("view.rs");
impl Expected {
    fn classify(&self) -> (u32, String) {
        let t = self.goal().description();
        text(k::ct_holes_describe, &t.p, &t.a, "", "", "")
    }
    fn describe(&self) -> String {
        self.classify().1
    }
    fn concrete_ty(&self) -> Option<&Ty> {
        if self.classify().0 == 0 {
            return None;
        }
        match self {
            Self::Ty(t) => Some(t),
            _ => unreachable!(),
        }
    }
}
fn collect_scope_and_candidates(s: &Scope, e: &Expected) -> (Vec<(String, String)>, Vec<String>) {
    let (t, rows) = e.goal().scope(s);
    let out = crate::ho::ask(k::ct_holes_scope, &t.p, t.a.as_bytes(), "", "", &[]).1;
    let mut visible = vec![];
    let mut candidates = vec![];
    for row in out.chunks_exact(8) {
        let (name, _, ty) = rows[u32::from_le_bytes(row[..4].try_into().unwrap()) as usize];
        visible.push((name.clone(), ty.to_string()));
        if row[4] != 0 {
            candidates.push(name.clone())
        }
    }
    (visible, candidates)
}

pub(crate) fn collect_and_report(
    f: &File,
    types: &Types,
    ex: &contract_syntax::Expanded,
    requested: &[Span],
    sink: &mut Sink,
) {
    let mut visited: Vec<_> = sink.holes.iter().map(|(&s, x)| (s, x.clone())).collect();
    if !requested.is_empty() {
        HoleWalker {
            file: f,
            types,
            holes: &mut visited,
        }
        .walk(ex);
    }
    let sites: Vec<_> = visited.iter().map(|r| r.0).collect();
    let tape = io::publication(&sites, requested);
    let out = crate::ho::ask(k::ct_holes_publish, &tape, &[], "", "", &[]).1;
    if out.is_empty() {
        return;
    }
    let mut known = vec![];
    for bytes in out.chunks_exact(4) {
        let i = u32::from_le_bytes(bytes.try_into().unwrap()) as usize;
        let (site, info) = if let Some(row) = visited.get(i) {
            row.clone()
        } else {
            (
                requested[i - visited.len()],
                HoleInfo {
                    context: "expression".into(),
                    expected: Expected::Any.describe(),
                    in_scope: vec![],
                    candidates: vec![],
                },
            )
        };
        known.push(site);
        sink.holes.insert(site, info);
    }
    let mut declarations = vec![];
    for c in f.components.iter().chain([&ex.root]) {
        for s in &c.states {
            declarations.push((s.span, &s.expr))
        }
        for d in &c.derives {
            declarations.push((d.span, &d.expr))
        }
    }
    sink.errors.retain(|error| {
        let t = io::suppression(error.id, error.span, requested, &known, &declarations);
        crate::ho::ask(k::ct_holes_suppress, &t.p, t.a.as_bytes(), "", "", &[]).0 == 0
    });
    for span in known {
        sink.push(TypeError {
            id: "type-hole",
            message: sink.holes[&span].format_message(),
            span,
        })
    }
}
struct HoleWalker<'a, 'b> {
    file: &'a File,
    types: &'a Types,
    holes: &'b mut Vec<(Span, HoleInfo)>,
}
impl HoleWalker<'_, '_> {
    fn record(&mut self, span: Span, expected: &Expected, context: &str, scope: &Scope) {
        let (in_scope, candidates) = collect_scope_and_candidates(scope, expected);
        self.holes.push((
            span,
            HoleInfo {
                context: context.into(),
                expected: expected.describe(),
                in_scope,
                candidates,
            },
        ))
    }
}

fn scope_with(s: &Scope, name: &str, r: Ref, t: Ty) -> Scope {
    let mut inner = s.clone();
    inner.push(vec![(name.into(), r, t)]);
    inner
}
fn elem(ty: &Ty) -> Ty {
    match ty {
        Ty::List(t) | Ty::BoundedList(t, _) | Ty::Option(t) => (**t).clone(),
        _ => Ty::Unknown,
    }
}
fn fixed(code: u32) -> Expected {
    match code {
        0 => Expected::Any,
        1 => Expected::Ty(Ty::Number),
        2 => Expected::Ty(Ty::Bool),
        3 => Expected::Ty(Ty::String),
        4 => Expected::NumericOrString,
        5 => Expected::ListOf,
        6 => Expected::OptionOf,
        7 => Expected::StyleValue,
        _ => unreachable!(),
    }
}
fn operator(tag: u32) -> u32 {
    crate::ho::ask(k::ct_holes_plan, &[7, tag], &[], "", "", &[]).0
}
fn choose(op: u32, parent: &Expected, other: &[Ty]) -> Expected {
    let inherited = parent.concrete_ty();
    let mut p = vec![op, inherited.map(io::tag).unwrap_or(12)];
    p.extend(other.iter().map(io::tag));
    let code = crate::ho::ask(k::ct_holes_expect, &p, &[], "", "", &[]).0;
    match code {
        8 => parent.clone(),
        9 => Expected::Ty(elem(inherited.unwrap())),
        10.. => Expected::Ty(other[code as usize - 10].clone()),
        _ => fixed(code),
    }
}
impl HoleWalker<'_, '_> {
    fn attr_expected(&self, tag: &str, name: &str) -> Expected {
        let mut p = [payload::HANDLERS.contains(&name) as u32, 0];
        let mut op = text(k::ct_holes_attr, &p, tag, name, "", "").0;
        if op != 7 && name != "style" {
            p[1] = self.types.shapes.style_attr.is_some_and(|cb| cb(name)) as u32;
            if p[1] != 0 {
                op = text(k::ct_holes_attr, &p, tag, name, "", "").0
            }
        }
        match op {
            7 => Expected::ActionFor {
                event: name.into(),
                control: Some(tag.into()),
            },
            3 => Expected::StyleValue,
            5 => fixed(2),
            4 => fixed(3),
            1 => fixed(1),
            _ => unreachable!(),
        }
    }
    fn infer(&self, x: &Expr, s: &Scope) -> Ty {
        if matches!(x, Expr::Hole(_)) {
            return Ty::Unknown;
        }
        infer(x, s, &self.types.shapes).unwrap_or(Ty::Unknown)
    }
    fn call(
        &mut self,
        expr: bool,
        name: &str,
        args: &[Expr],
        parent: &Expected,
        s: &Scope,
        c: Option<&Component>,
    ) {
        let shapes = &self.types.shapes;
        let fields = shapes.map.get(name);
        let function = shapes.fns.get(name);
        let action = match s.lookup(name) {
            Some((_, Ty::Action(Some(v)))) => Some(v),
            _ => c.and_then(|owner| {
                let ci = self
                    .file
                    .components
                    .iter()
                    .position(|x| x.name == owner.name)?;
                let ai = owner.actions.iter().position(|a| a.name == name)?;
                self.types.components.get(ci)?.actions.get(ai)
            }),
        };
        let named = args.iter().any(|a| matches!(a, Expr::NamedArg(..)));
        let outer = parent.concrete_ty();
        for (i, x) in args.iter().enumerate() {
            let label = if let Expr::NamedArg(key, ..) = x {
                Some(key)
            } else {
                None
            };
            let field = fields.and_then(|v| {
                if named {
                    v.iter().find(|(k, _)| Some(k) == label)
                } else {
                    v.get(i)
                }
            });
            let key = label
                .map(String::as_str)
                .or_else(|| field.map(|r| r.0.as_str()))
                .unwrap_or("arg");
            let candidate = if expr && fields.is_some() {
                field.map(|r| &r.1)
            } else if expr && function.is_some() {
                function.and_then(|r| r.0.get(i))
            } else {
                action.and_then(|v| v.get(i))
            };
            let other = if name == "includes" && args.len() == 2 {
                self.infer(&args[1 - i], s)
            } else {
                Ty::Unknown
            };
            let p = [
                expr as u32,
                fields.is_some() as u32,
                function.is_some() as u32,
                named as u32,
                label.is_some() as u32,
                i as u32,
                args.len() as u32,
                matches!(x, Expr::Arrow { .. }) as u32,
                outer.map(io::tag).unwrap_or(12),
                io::tag(&other),
                candidate.map(io::tag).unwrap_or(12),
                field.is_some() as u32,
                matches!(x,Expr::Call(m,..) if m=="map") as u32,
            ];
            let (code, ctx) = text(k::ct_holes_call, &p, name, key, "", "");
            let want = match code & 15 {
                9 => Expected::Ty(elem(outer.unwrap())),
                10 => Expected::Ty(candidate.unwrap().clone()),
                11 => Expected::Ty(Ty::Record(name.into())),
                12 => Expected::Ty(Ty::List(Box::new(other))),
                13 => Expected::Ty(elem(&other)),
                op => fixed(op),
            };
            if code & 16 != 0 {
                let Expr::Arrow { params, body, .. } = x else {
                    unreachable!()
                };
                let mut sc = s.clone();
                if let Some(n) = params.first() {
                    let t = self.infer(&args[0], s);
                    let value = match t {
                        Ty::List(v) | Ty::BoundedList(v, _) => *v,
                        _ => Ty::Unknown,
                    };
                    sc = scope_with(&sc, n, Ref::Item(0), value)
                }
                if let Some(n) = params.get(1) {
                    sc = scope_with(&sc, n, Ref::Index(0), Ty::Number)
                }
                self.check_expr(body, &want, &ctx, &sc, c)
            } else {
                self.check_expr(x, &want, &ctx, s, c)
            }
        }
    }
}
impl HoleWalker<'_, '_> {
    fn bind_match_arm_scope(
        &self,
        s: &Scope,
        subject: Option<&Ty>,
        outcome: Option<&OutcomeSubject>,
        pattern: &MatchPattern,
    ) -> Scope {
        let MatchPattern::Variant {
            variant, bindings, ..
        } = pattern
        else {
            return s.clone();
        };
        let fields = if let Some(Ty::TaggedEnum(key)) = subject {
            self.types
                .shapes
                .tagged_enums
                .get(key)
                .and_then(|v| v.iter().find(|r| r.0 == *variant))
                .map(|r| r.1.as_slice())
                .unwrap_or_default()
        } else {
            &[]
        };
        let mut inner = s.clone();
        for (i, name) in bindings.iter().enumerate() {
            let p = [
                outcome.is_some() as u32,
                i as u32,
                subject.is_some() as u32,
                fields.len() as u32,
            ];
            let ty = match text(k::ct_holes_bind, &p, variant, name, "", "").0 {
                0 => continue,
                1 => subject.unwrap().clone(),
                2 => Ty::Record("Failure".into()),
                3 => Ty::Unknown,
                4 => fields[i].1.clone(),
                _ => unreachable!(),
            };
            inner = scope_with(&inner, name, Ref::Bound(0), ty);
        }
        inner
    }
}
impl HoleWalker<'_, '_> {
    fn pair(
        &mut self,
        op: u32,
        l: &Expr,
        r: &Expr,
        parent: &Expected,
        label: &str,
        s: &Scope,
        c: Option<&Component>,
    ) {
        let a = self.infer(l, s);
        let b = self.infer(r, s);
        self.check_expr(l, &choose(op, parent, &[b]), label, s, c);
        self.check_expr(r, &choose(op, parent, &[a]), label, s, c)
    }
    fn option_scope(&self, s: &Scope, x: &Expr, name: &str) -> Scope {
        let t = match self.infer(x, s) {
            Ty::Option(v) => *v,
            _ => Ty::Unknown,
        };
        scope_with(s, name, Ref::Bound(0), t)
    }
    fn check_expr(
        &mut self,
        x: &Expr,
        e: &Expected,
        label: &str,
        s: &Scope,
        c: Option<&Component>,
    ) {
        let shapes = &self.types.shapes;
        match x {
            Expr::Hole(sp) => self.record(*sp, e, label, s),
            Expr::Typed(inner, t, _) => {
                let want = shapes
                    .resolve(t)
                    .map(Expected::Ty)
                    .unwrap_or_else(|_| e.clone());
                self.check_expr(inner, &want, label, s, c)
            }
            Expr::Some(inner, _) => self.check_expr(inner, &choose(3, e, &[]), label, s, c),
            Expr::List(items, _) => {
                let types: Vec<_> = items.iter().map(|x| self.infer(x, s)).collect();
                let want = choose(4, e, &types);
                for item in items {
                    self.check_expr(item, &want, "list element", s, c)
                }
            }
            Expr::Unary(op, v, _) => self.check_expr(
                v,
                &choose(operator(if *op == UnOp::Neg { 0 } else { 1 }), e, &[]),
                label,
                s,
                c,
            ),
            Expr::Binary(op, l, r, _) => {
                let tag = operator(match op {
                    BinOp::And => 2,
                    BinOp::Or => 3,
                    BinOp::Sub => 4,
                    BinOp::Mul => 5,
                    BinOp::Div => 6,
                    BinOp::Rem => 7,
                    BinOp::Add => 8,
                    BinOp::Eq => 9,
                    BinOp::Ne => 10,
                    BinOp::Lt => 11,
                    BinOp::Le => 12,
                    BinOp::Gt => 13,
                    BinOp::Ge => 14,
                });
                self.pair(tag, l, r, e, label, s, c)
            }
            Expr::Ternary(cond, l, r, _) => {
                self.check_expr(cond, &choose(2, e, &[]), "condition", s, c);
                self.pair(8, l, r, e, label, s, c)
            }
            Expr::Let {
                name, value, body, ..
            } => {
                self.site(value, 6, name, "", None, s, c);
                let inner = scope_with(s, name, Ref::Local(0), self.infer(value, s));
                self.check_expr(body, e, label, &inner, c)
            }
            Expr::Match {
                subject,
                var,
                some,
                none,
                ..
            } => {
                self.check_expr(subject, &choose(11, e, &[]), "match subject", s, c);
                let inner = self.option_scope(s, subject, var);
                let want = choose(9, e, &[self.infer(some, &inner), self.infer(none, s)]);
                self.check_expr(some, &want, label, &inner, c);
                self.check_expr(none, &want, label, s, c)
            }
            Expr::EnumMatch {
                subject,
                outcome,
                arms,
                ..
            } => {
                self.check_expr(subject, &choose(0, e, &[]), "match subject", s, c);
                let ty = infer(subject, s, shapes).ok();
                let scopes: Vec<_> = arms
                    .iter()
                    .map(|a| {
                        self.bind_match_arm_scope(s, ty.as_ref(), outcome.as_deref(), &a.pattern)
                    })
                    .collect();
                let choices: Vec<_> = arms
                    .iter()
                    .zip(&scopes)
                    .map(|(a, s)| self.infer(&a.body, s))
                    .collect();
                let want = choose(9, e, &choices);
                for (a, inner) in arms.iter().zip(&scopes) {
                    self.check_expr(&a.body, &want, label, inner, c)
                }
            }
            Expr::Template(v, _) => {
                for part in v {
                    if let TemplatePart::Expr(x) = part {
                        self.check_expr(x, &choose(10, e, &[]), "template interpolation", s, c)
                    }
                }
            }
            Expr::EnumVariant {
                enum_name,
                variant,
                args,
                ..
            } => {
                let fields = shapes
                    .tagged_enums
                    .get(enum_name)
                    .and_then(|v| v.iter().find(|r| r.0 == *variant));
                for (i, x) in args.iter().enumerate() {
                    self.site(
                        x,
                        21,
                        enum_name,
                        variant,
                        fields.and_then(|r| r.1.get(i)).map(|v| v.1.clone()),
                        s,
                        c,
                    )
                }
            }
            Expr::Call(name, args, _) => self.call(true, name, args, e, s, c),
            Expr::RecordUpdate { base, fields, span } => {
                self.check_expr(base, e, "record update base", s, c);
                let ty = match self.infer(base, s) {
                    Ty::Record(name) => Some(name),
                    _ => shapes.record_update_shape(*span),
                };
                for arg in fields {
                    if let Expr::NamedArg(key, x, _) = arg {
                        let t = ty
                            .as_ref()
                            .and_then(|n| shapes.field(n, key))
                            .map(|(_, t)| t.clone());
                        self.site(x, 22, ty.as_deref().unwrap_or("with"), key, t, s, c)
                    }
                }
            }
            Expr::Member(v, ..) | Expr::OutcomeIs { subject: v, .. } => {
                self.check_expr(v, &choose(0, e, &[]), label, s, c)
            }
            Expr::NamedArg(_, v, _)
            | Expr::ParseId { expr: v, .. }
            | Expr::Arrow { body: v, .. } => self.check_expr(v, &choose(12, e, &[]), label, s, c),
            Expr::Bool(..)
            | Expr::Str(..)
            | Expr::Number(..)
            | Expr::Ident(..)
            | Expr::None(..) => {}
        }
    }
}
fn site_plan(
    op: u32,
    a: &str,
    b: &str,
    ty: Option<Ty>,
    fallback: Option<Expected>,
) -> (Expected, String) {
    let p = [
        op,
        ty.is_some() as u32,
        ty.as_ref().map(io::tag).unwrap_or(12),
    ];
    let (k, label) = text(k::ct_holes_site, &p, a, b, "", "");
    (
        match k {
            8 => fallback.unwrap(),
            9 => Expected::ViewNode,
            10 => Expected::Ty(ty.unwrap()),
            _ => fixed(k),
        },
        label,
    )
}
impl HoleWalker<'_, '_> {
    fn site(
        &mut self,
        x: &Expr,
        op: u32,
        a: &str,
        b: &str,
        ty: Option<Ty>,
        s: &Scope,
        c: Option<&Component>,
    ) {
        let (goal, label) = site_plan(op, a, b, ty, None);
        self.check_expr(x, &goal, &label, s, c)
    }
    fn prop(&self, component: &str, key: &str) -> Option<Ty> {
        let (i, c) = self
            .file
            .components
            .iter()
            .enumerate()
            .find(|r| r.1.name == component)?;
        let j = c.props.iter().position(|p| p.name == key)?;
        self.types.components.get(i)?.props.get(j).cloned()
    }
    fn walk(&mut self, expanded: &contract_syntax::Expanded) {
        let file = self.file;
        let types = self.types;
        let v = file.names.vnext();
        let defaults: Vec<_> = v.into_iter().flat_map(|x| &x.prop_defaults).collect();
        let schedule = [
            5,
            file.fns.len() as u32,
            defaults.len() as u32,
            file.asserts().len() as u32,
            file.assert_scenarios().len() as u32,
            file.previews().len() as u32,
            file.components.len().min(types.components.len()) as u32,
            types.components.len() as u32,
        ];
        let s = Scope::default();
        for (op, i) in crate::vnext::requests(&schedule, "") {
            match op {
                1 => {
                    let f = &file.fns[i];
                    let mut s = Scope::default();
                    for (i, p) in f.params.iter().enumerate() {
                        let t = types
                            .shapes
                            .fns
                            .get(&f.name)
                            .and_then(|r| r.0.get(i))
                            .cloned()
                            .or_else(|| types.shapes.resolve(p.ty.as_ref()?).ok())
                            .unwrap_or(Ty::Unknown);
                        s = scope_with(&s, &p.name, Ref::Param(i as u32), t)
                    }
                    self.site(
                        &f.body,
                        20,
                        &f.name,
                        "",
                        types.shapes.resolve(&f.ret).ok(),
                        &s,
                        None,
                    )
                }
                2 => {
                    let ((c, k), x) = defaults[i];
                    self.site(x, 23, c, k, self.prop(c, k), &s, None)
                }
                3 => {
                    let a = &v.unwrap().asserts[i];
                    if let Some(r) = &a.rhs {
                        self.pair(7, &a.lhs, r, &Expected::Any, "assert", &s, None)
                    } else {
                        self.site(&a.lhs, 27, "", "", None, &s, None)
                    }
                }
                4 => {
                    let sc = &v.unwrap().assert_scenarios[i];
                    for a in &sc.args {
                        self.site(
                            &a.value,
                            24,
                            &sc.component,
                            &a.name,
                            self.prop(&sc.component, &a.name),
                            &s,
                            None,
                        )
                    }
                }
                5 => {
                    let p = &v.unwrap().previews[i];
                    for a in &p.options {
                        self.site(&a.value, 25, &a.name, "", None, &s, None)
                    }
                    for a in &p.provides {
                        self.site(&a.expr, 26, &a.name, "", None, &s, None)
                    }
                    self.check_nodes(&p.body, &s, None)
                }

                6 | 7 => {
                    let c = if op == 6 {
                        &file.components[i]
                    } else {
                        &expanded.root
                    };
                    let ct = &types.components[i];
                    self.check_component(c, ct, &types.component_scope(c, ct))
                }
                _ => unreachable!(),
            }
        }
    }
    fn source(&self, name: &str, i: usize) -> Option<Ty> {
        let p = self
            .file
            .sources
            .iter()
            .find(|s| s.name == name)?
            .params
            .get(i)?;
        self.types.shapes.resolve(p.ty.as_ref()?).ok()
    }
    fn check_component(&mut self, c: &Component, ct: &crate::ComponentTypes, s: &Scope) {
        let shapes = &self.types.shapes;
        let schedule = [
            6,
            c.states.len() as u32,
            c.derives.len() as u32,
            c.resources.len() as u32,
            c.actions.len() as u32,
            0,
        ];
        for (op, i) in crate::vnext::requests(&schedule, "") {
            match op {
                1 => {
                    let v = &c.states[i];
                    match &v.expr {
                        Expr::Typed(x, t, _) => {
                            self.site(x, 30, &v.name, "", shapes.resolve(t).ok(), s, Some(c))
                        }
                        x => self.site(x, 0, &v.name, "", ct.slots.get(i).cloned(), s, Some(c)),
                    }
                }
                2 => {
                    let d = &c.derives[i];
                    self.site(
                        &d.expr,
                        1,
                        &d.name,
                        "",
                        ct.derives.get(i).cloned(),
                        s,
                        Some(c),
                    )
                }
                3 => {
                    let r = &c.resources[i];
                    let request = r.pages.as_ref().map(|pages| {
                        let cursor = shapes.page_cursor(pages).unwrap_or(Ty::Unknown);
                        let page = shapes.resolve(&r.shape).unwrap_or(Ty::Unknown);
                        let next = s.page_next(pages, &page, &cursor);
                        let args = s.page_args(pages, &cursor);
                        self.site(
                            &pages.next,
                            2,
                            &r.name,
                            "",
                            Some(Ty::Option(Box::new(cursor))),
                            &next,
                            Some(c),
                        );
                        args
                    });
                    for (i, x) in r.args.iter().enumerate() {
                        self.site(
                            x,
                            3,
                            &r.name,
                            "",
                            self.source(&r.source, i),
                            request.as_ref().unwrap_or(s),
                            Some(c),
                        )
                    }
                    if let Some(gate) = &r.gate {
                        self.site(gate, 4, &r.name, "", None, s, Some(c))
                    }
                }
                4 => {
                    let a = &c.actions[i];
                    let mut inner = s.clone();
                    for (j, p) in a.params.iter().enumerate() {
                        let t = ct
                            .actions
                            .get(i)
                            .and_then(|v| v.get(j))
                            .cloned()
                            .or_else(|| shapes.resolve(p.ty.as_ref()?).ok())
                            .unwrap_or(Ty::Unknown);
                        inner = scope_with(&inner, &p.name, Ref::Param(j as u32), t)
                    }
                    for req in &a.requires {
                        self.site(&req.expr, 5, &a.name, "", None, &inner, Some(c))
                    }
                    self.check_stmts(&a.body, &inner, c)
                }
                5 => self.check_nodes(&c.view, s, Some(c)),
                _ => unreachable!(),
            }
        }
    }
    fn check_stmts(&mut self, body: &[Stmt], s: &Scope, c: &Component) {
        let mut inner = s.clone();
        for stmt in body {
            let s = &inner;
            match stmt {
                Stmt::Assign { target, expr, .. } => self.site(
                    expr,
                    7,
                    target,
                    "",
                    s.lookup(target).map(|v| v.1.clone()),
                    s,
                    Some(c),
                ),
                Stmt::Let { name, expr, .. } => {
                    self.site(expr, 6, name, "", None, s, Some(c));
                    inner = scope_with(s, name, Ref::Local(0), self.infer(expr, s))
                }
                Stmt::Command { name, args, .. }
                | Stmt::Call {
                    action: name, args, ..
                } => self.call(false, name, args, &Expected::Any, s, Some(c)),
                Stmt::Send { source, args, .. } => {
                    for (i, x) in args.iter().enumerate() {
                        self.site(x, 8, source, "", self.source(source, i), s, Some(c))
                    }
                }
                Stmt::If {
                    cond,
                    then,
                    otherwise,
                    ..
                } => {
                    self.site(cond, 9, "", "", None, s, Some(c));
                    self.check_stmts(then, s, c);
                    self.check_stmts(otherwise, s, c)
                }
                Stmt::Match {
                    subject,
                    some,
                    none,
                    ..
                } => {
                    self.site(subject, 10, "", "", None, s, Some(c));
                    self.check_stmts(&some.1, &self.option_scope(s, subject, &some.0), c);
                    self.check_stmts(none, s, c)
                }
                Stmt::MatchArms {
                    subject,
                    outcome,
                    arms,
                    ..
                } => {
                    self.site(subject, 16, "", "", None, s, Some(c));
                    let ty = infer(subject, s, &self.types.shapes).ok();
                    for a in arms {
                        self.check_stmts(
                            &a.body,
                            &self.bind_match_arm_scope(
                                s,
                                ty.as_ref(),
                                outcome.as_deref(),
                                &a.pattern,
                            ),
                            c,
                        )
                    }
                }
                Stmt::Refresh { .. } | Stmt::More { .. } | Stmt::Retry { .. } => {}
            }
        }
    }
}
impl HoleWalker<'_, '_> {
    fn check_nodes(&mut self, nodes: &[Node], s: &Scope, c: Option<&Component>) {
        for node in nodes {
            match node {
                Node::Hole(sp) => {
                    let (want, label) = site_plan(28, "", "", None, None);
                    self.record(*sp, &want, &label, s)
                }
                Node::Element {
                    tag,
                    positional,
                    attrs,
                    children,
                    ..
                } => {
                    for x in positional {
                        self.site(x, 11, tag, "", None, s, c)
                    }
                    for a in attrs {
                        let (goal, label) = site_plan(
                            29,
                            tag,
                            &a.name,
                            None,
                            Some(self.attr_expected(tag, &a.name)),
                        );
                        self.check_expr(&a.value, &goal, &label, s, c)
                    }
                    self.check_nodes(children, s, c)
                }
                Node::Use {
                    name,
                    args,
                    children,
                    ..
                } => {
                    for a in args {
                        self.site(&a.value, 12, name, &a.name, self.prop(name, &a.name), s, c)
                    }
                    self.check_nodes(children, s, c)
                }
                Node::When {
                    cond,
                    then,
                    otherwise,
                    ..
                } => {
                    self.site(cond, 13, "", "", None, s, c);
                    self.check_nodes(then, s, c);
                    self.check_nodes(otherwise, s, c)
                }
                Node::Each {
                    list,
                    key,
                    var,
                    index,
                    body,
                    ..
                } => {
                    self.site(list, 14, "", "", None, s, c);
                    let value = match self.infer(list, s) {
                        Ty::List(v) | Ty::BoundedList(v, _) => *v,
                        _ => Ty::Unknown,
                    };
                    let mut next = scope_with(s, var, Ref::Item(0), value);
                    if let Some(n) = index {
                        next = scope_with(&next, n, Ref::Index(0), Ty::Number)
                    }
                    self.site(key, 15, "", "", None, &next, c);
                    self.check_nodes(body, &next, c)
                }
                Node::Match {
                    subject,
                    some,
                    none,
                    ..
                } => {
                    self.site(subject, 10, "", "", None, s, c);
                    self.check_nodes(&some.1, &self.option_scope(s, subject, &some.0), c);
                    self.check_nodes(none, s, c)
                }
                Node::MatchArms {
                    subject,
                    outcome,
                    arms,
                    ..
                } => {
                    self.site(subject, 16, "", "", None, s, c);
                    let ty = infer(subject, s, &self.types.shapes).ok();
                    for a in arms {
                        self.check_nodes(
                            &a.body,
                            &self.bind_match_arm_scope(
                                s,
                                ty.as_ref(),
                                outcome.as_deref(),
                                &a.pattern,
                            ),
                            c,
                        )
                    }
                }
                Node::Let {
                    name, value, body, ..
                } => {
                    self.site(value, 6, name, "", None, s, c);
                    self.check_nodes(
                        body,
                        &scope_with(s, name, Ref::Local(0), self.infer(value, s)),
                        c,
                    )
                }
                Node::WithStyle { attrs, body, .. } => {
                    for a in attrs {
                        self.site(&a.value, 17, &a.name, "", None, s, c)
                    }
                    self.check_nodes(body, s, c)
                }
                Node::Section {
                    attrs, when, body, ..
                } => {
                    for a in attrs {
                        self.site(&a.value, 18, &a.name, "", None, s, c)
                    }
                    if let Some(x) = when {
                        self.site(x, 19, "", "", None, s, c)
                    }
                    self.check_nodes(body, s, c)
                }
                Node::Children { .. } | Node::Empty(_) | Node::Slot { .. } => {}
            }
        }
    }
}
