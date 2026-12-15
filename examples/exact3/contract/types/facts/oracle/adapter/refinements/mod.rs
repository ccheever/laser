// These views borrow Exact's AST, type indices and diagnostic sink.
// K selects targets and effects. Numeric and sequence facts cross
// this boundary as one flag word and four binary64 half words.
mod domain;
mod eval;
use crate::{
    fa::{ask, k, text},
    fa_input as io, infer, Scope, Sink, Ty, TypeError, Types,
};
use contract_syntax::ast::vnext::{RefinementKind, RefinementTarget, ScalarRefinement};
use contract_syntax::{Component, Expr, File, Node, Span, Stmt, TemplatePart};
use domain::{describe_kind, FactEnv, Interval, SeqFact, VarFact};
use eval::{decode, raw, scope_with, strip_typed};
use RefinementTarget as Target;

// The attachment is a borrowed AST handle. K stores its index in the
// same 20-byte cell as a fact and publishes replacements on duplicates.
#[derive(Default)]
struct Bank<'a> {
    index: FactEnv,
    refs: Vec<&'a ScalarRefinement>,
}
fn target_key(key: &Target) -> String {
    // Lexicographic enum tag and fields. Escape embedded NUL so that
    // a delimiter sorts before every continuation, even another NUL.
    let (tag, fields): (u8, &[&str]) = match key {
        Target::ShapeField { shape, field } => (0, &[shape, field]),
        Target::Prop { component, prop } => (1, &[component, prop]),
        Target::State { component, state } => (2, &[component, state]),
        Target::FnParam { func, param } => (3, &[func, param]),
        Target::FnRet { func } => (4, &[func]),
        Target::ActionParam {
            component,
            action,
            param,
        } => (5, &[component, action, param]),
        Target::Data { name } => (6, &[name]),
    };
    let mut out = String::from(char::from(tag));
    for field in fields {
        out.push_str(&field.replace('\0', "\0\x01"));
        out.push_str("\0\0")
    }
    out
}
impl<'a> Bank<'a> {
    fn new() -> Self {
        Self::default()
    }
    fn insert(&mut self, key: Target, r: &'a ScalarRefinement) {
        let id = u32::try_from(self.refs.len()).unwrap();
        self.index.publish(&target_key(&key), &[1, id, 0, 0, 0, 0]);
        self.refs.push(r);
    }
    fn is_empty(&self) -> bool {
        self.refs.is_empty()
    }
    fn entry(&self, name: &str) -> Option<&&'a ScalarRefinement> {
        let cell = self.index.lookup(name)?;
        self.refs
            .get(u32::from_le_bytes(cell[..4].try_into().unwrap()) as usize)
    }
    fn get(&self, key: &Target) -> Option<&&'a ScalarRefinement> {
        self.entry(&target_key(key))
    }
    fn values(&self) -> impl Iterator<Item = &&'a ScalarRefinement> {
        self.index
            .keys()
            .into_iter()
            .map(move |name| self.entry(&name).unwrap())
    }
    fn keys(&self) -> impl Iterator<Item = &'a Target> + '_ {
        self.values().map(|r| &r.target)
    }
}
impl<'a> FromIterator<(Target, &'a ScalarRefinement)> for Bank<'a> {
    fn from_iter<T: IntoIterator<Item = (Target, &'a ScalarRefinement)>>(it: T) -> Self {
        let mut result = Self::new();
        for (key, r) in it {
            result.insert(key, r)
        }
        result
    }
}
#[derive(Clone, Default)]
struct LocalNames(FactEnv);
impl LocalNames {
    fn insert(&mut self, name: String) {
        self.0.publish(&name, &[1, 1, 0, 0, 0, 0]);
    }
    fn contains(&self, name: &str) -> bool {
        self.0.lookup(name).is_some()
    }
}

struct Checker<'a, 'b> {
    file: &'a File,
    types: &'a Types,
    by_target: Bank<'a>,
    fn_summaries: FactEnv,
    sink: &'b mut Sink,
}

fn words(data: &[u8]) -> impl Iterator<Item = usize> + '_ {
    data.chunks_exact(4)
        .map(|q| u32::from_le_bytes(q.try_into().unwrap()) as usize)
}
fn refusal(sink: &mut Sink, span: Span, (code, message): (u32, String)) {
    if code == 0 {
        return;
    }
    let id = [
        "",
        "type-refinement-type",
        "type-refinement-violated",
        "type-refinement-unproved",
        "type-refinement-untrusted-ingress",
    ][code as usize];
    sink.push(TypeError { id, message, span });
}
fn target_ty(file: &File, types: &Types, target: &Target) -> Option<Ty> {
    let component = |key: &str| {
        let (i, c) = file
            .components
            .iter()
            .enumerate()
            .find(|(_, c)| c.name == key)?;
        Some((c, types.components.get(i)?))
    };
    Some(
        match target {
            Target::ShapeField { shape, field } => {
                &types
                    .shapes
                    .map
                    .get(shape)?
                    .iter()
                    .find(|(k, _)| k == field)?
                    .1
            }
            Target::Prop { component: k, prop } => {
                let (c, ct) = component(k)?;
                ct.props
                    .get(c.props.iter().position(|p| p.name == *prop)?)?
            }
            Target::State {
                component: k,
                state,
            } => {
                let (c, ct) = component(k)?;
                ct.slots
                    .get(c.states.iter().position(|s| s.name == *state)?)?
            }
            Target::ActionParam {
                component: k,
                action,
                param,
            } => {
                let (c, ct) = component(k)?;
                let (i, a) = c
                    .actions
                    .iter()
                    .enumerate()
                    .find(|(_, a)| a.name == *action)?;
                ct.actions
                    .get(i)?
                    .get(a.params.iter().position(|p| p.name == *param)?)?
            }
            Target::FnParam { func, param } => {
                let f = file.fns.iter().find(|f| f.name == *func)?;
                types
                    .shapes
                    .fns
                    .get(func)?
                    .0
                    .get(f.params.iter().position(|p| p.name == *param)?)?
            }
            Target::FnRet { func } => &types.shapes.fns.get(func)?.1,
            Target::Data { name } => &types.shapes.static_data.get(name)?.0,
        }
        .clone(),
    )
}
fn kind_matches_ty(knd: &RefinementKind, ty: &Ty) -> bool {
    text(
        k::ct_facts_verdict,
        &[0, io::requirement(knd, io::RAW, false)[0], io::tag(ty)],
        "",
        "",
        "",
        "",
    )
    .0 == 0
}
fn check_untrusted_ingress(file: &File, types: &Types, by_target: &Bank<'_>, sink: &mut Sink) {
    let refs: Vec<_> = by_target
        .values()
        .copied()
        .filter(|r| matches!(r.target, Target::ShapeField { .. }))
        .collect();
    let mut root = |op, u: &str, v: &str, t: &Ty, s| {
        let p = io::ingress(&types.shapes, t, &refs);
        let out = ask(k::ct_facts_ingress, &p, &[], "", "", &[]).1;
        for i in words(&out) {
            let r = refs[i];
            refusal(
                sink,
                s,
                text(
                    k::ct_facts_verdict,
                    &[3, op],
                    u,
                    v,
                    &r.target.describe(),
                    &describe_kind(&r.kind),
                ),
            );
        }
    };
    let resolve = |ty| types.shapes.resolve(ty).ok();
    for x in &file.sources {
        if let Some(t) = resolve(&x.shape) {
            root(0, &x.name, "", &t, x.span)
        }
    }
    for x in file.collections() {
        root(1, &x.name, "", &Ty::Record(x.shape.clone()), x.span)
    }
    for c in &file.components {
        for x in &c.resources {
            if let Some(t) = resolve(&x.shape) {
                root(2, &c.name, &x.name, &t, x.span)
            }
        }
        for x in &c.mutations {
            if let Some(t) = resolve(&x.shape) {
                root(3, &c.name, &x.name, &t, x.span)
            }
        }
    }
}

fn join_envs_into(dst: &mut FactEnv, branches: &[&FactEnv]) {
    for key in dst.keys() {
        let mut p = vec![];
        for b in branches {
            io::arg(&mut p, raw(b.get(&key).unwrap_or_default()));
        }
        let (code, out) = ask(k::ct_facts_merge, &p, &[], "", "", &[]);
        if !out.is_empty() {
            dst.insert(key, decode(code, &out));
        }
    }
}
fn flow(op: u32, t: Option<&Ty>, r: Option<&ScalarRefinement>, local: bool, key: &str) -> u32 {
    let flags = r.is_some() as u32 | ((local as u32) << 1) | ((t.is_some() as u32) << 2);
    text(
        k::ct_facts_flow,
        &[0, op, t.map(io::tag).unwrap_or(12), flags],
        key,
        "",
        "",
        "",
    )
    .0
}
fn advance(count: usize, pass: u32, changed: bool) -> bool {
    text(
        k::ct_facts_flow,
        &[1, count as u32, pass, changed as u32],
        "",
        "",
        "",
        "",
    )
    .0 != 0
}
impl<'a> Checker<'a, '_> {
    fn verify_expr(&mut self, e: &Expr, r: &ScalarRefinement, env: &FactEnv, scope: &Scope) {
        let x = strip_typed(e);
        let f = self.eval_fact(x, env, scope);
        let p = io::requirement(&r.kind, raw(f), matches!(x, Expr::Hole(_)));
        refusal(
            self.sink,
            x.span(),
            text(
                k::ct_facts_verdict,
                &p,
                &r.target.describe(),
                &describe_kind(&r.kind),
                &f.num.describe(),
                "",
            ),
        )
    }
    fn verify(&mut self, e: &Expr, key: Target, env: &FactEnv, s: &Scope) {
        if let Some(&r) = self.by_target.get(&key) {
            self.verify_expr(e, r, env, s)
        }
    }
    fn property(
        &mut self,
        name: &str,
        k: &str,
        e: &Expr,
        env: &FactEnv,
        s: &Scope,
        c: Option<&Component>,
    ) {
        self.check_expr(e, env, s, c);
        self.verify(
            e,
            Target::Prop {
                component: name.into(),
                prop: k.into(),
            },
            env,
            s,
        )
    }
    fn targets(
        &mut self,
        mode: u32,
        name: Option<&str>,
        args: &[Expr],
        span: Span,
        env: &FactEnv,
        s: &Scope,
        c: Option<&Component>,
    ) {
        let key = name.unwrap_or_default();
        let shape = self.types.shapes.map.get(key);
        let fun = self.file.fns.iter().find(|f| f.name == key);
        let act = c.and_then(|c| c.actions.iter().find(|a| a.name == key));
        let mut refs = vec![];
        let mut token = |t: Target| match self.by_target.get(&t) {
            Some(&r) => {
                refs.push(r);
                refs.len() as u32
            }
            None => 0,
        };
        let field = |k: &str| Target::ShapeField {
            shape: key.into(),
            field: k.into(),
        };
        let mut rows = vec![];
        for (i, e) in args.iter().enumerate() {
            let named = if let Expr::NamedArg(n, ..) = e {
                Some(n)
            } else {
                None
            };
            rows.push([
                named.is_some() as u32,
                named.map(|k| token(field(k))).unwrap_or(0),
                shape
                    .and_then(|fs| fs.get(i))
                    .map(|(k, _)| token(field(k)))
                    .unwrap_or(0),
                fun.and_then(|f| f.params.get(i))
                    .map(|p| {
                        token(Target::FnParam {
                            func: key.into(),
                            param: p.name.clone(),
                        })
                    })
                    .unwrap_or(0),
                act.and_then(|a| a.params.get(i))
                    .map(|p| {
                        token(Target::ActionParam {
                            component: c.unwrap().name.clone(),
                            action: key.into(),
                            param: p.name.clone(),
                        })
                    })
                    .unwrap_or(0),
            ]);
        }
        let has = self
            .by_target
            .keys()
            .any(|k| matches!(k, Target::ShapeField { .. }));
        let p = io::target_packet(
            mode,
            if mode == 1 {
                name.is_some()
            } else {
                shape.is_some()
            },
            fun.is_some(),
            has,
            &rows,
        );
        let (code, out) = ask(k::ct_facts_targets, &p, &[], "", "", &[]);
        if code != 0 {
            return refusal(self.sink, span, (code, String::from_utf8(out).unwrap()));
        }
        for pair in out.chunks_exact(8) {
            let mut it = words(pair);
            let sel = it.next().unwrap();
            let mut x = &args[sel / 2];
            if sel % 2 != 0 {
                let Expr::NamedArg(_, v, _) = x else {
                    unreachable!()
                };
                x = v;
            }
            self.verify_expr(x, refs[it.next().unwrap()], env, s)
        }
    }
    fn seed(
        &self,
        env: &mut FactEnv,
        name: &str,
        ty: Option<&Ty>,
        key: Option<Target>,
        op: u32,
        local: bool,
    ) {
        let r = key.and_then(|key| self.by_target.get(&key).copied());
        let f = match flow(op, ty, r, local, name) {
            0 => return,
            1 => VarFact::from_kind(&r.unwrap().kind),
            2 => VarFact::from_ty(ty.unwrap_or(&Ty::Unit)),
            3 => VarFact::default(),
            _ => unreachable!(),
        };
        env.insert(name.into(), f);
    }
    fn bind(
        &self,
        env: &mut FactEnv,
        s: &mut Scope,
        key: &str,
        kind: u32,
        x: Option<&Expr>,
    ) -> bool {
        let t = x.and_then(|x| infer(x, s, &self.types.shapes).ok());
        let code = flow(kind, t.as_ref(), None, false, key);
        let (fact, ty) = match code & 7 {
            0 => return false,
            3 => (VarFact::default(), Ty::Unknown),
            4 => (self.eval_fact(x.unwrap(), env, s), t.unwrap_or(Ty::Unknown)),
            5 => {
                let Some(Ty::List(v) | Ty::BoundedList(v, ..) | Ty::Option(v)) = t else {
                    unreachable!()
                };
                (VarFact::from_ty(&v), *v)
            }
            6 => (
                VarFact {
                    num: Interval::from_range(0., f64::MAX),
                    seq: SeqFact::Unknown,
                },
                Ty::Number,
            ),
            _ => unreachable!(),
        };
        env.insert(key.into(), fact);
        if code & 8 != 0 {
            *s = scope_with(s, key, ty);
        }
        true
    }
    fn bound(&self, env: &FactEnv, s: &Scope, key: &str, kind: u32, x: &Expr) -> (FactEnv, Scope) {
        let mut e = env.clone();
        let mut sc = s.clone();
        self.bind(&mut e, &mut sc, key, kind, Some(x));
        (e, sc)
    }
    fn check_expr(&mut self, x: &Expr, env: &FactEnv, s: &Scope, c: Option<&Component>) {
        let mut tree = io::Tree::default();
        tree.expr(x);
        self.walk(&tree, env, s, c)
    }
    fn check_nodes(&mut self, nodes: &[Node], env: &FactEnv, s: &Scope, c: &Component) {
        let mut tree = io::Tree::default();
        tree.nodes(nodes);
        self.walk(&tree, env, s, Some(c))
    }
    fn walk(&mut self, tree: &io::Tree<'_>, base: &FactEnv, scope: &Scope, c: Option<&Component>) {
        use io::Syntax::{Expression as X, View as V};
        let commands = ask(k::ct_facts_visit, &tree.p, &[], "", "", &[]).1;
        let mut stack: Vec<(FactEnv, Scope)> = vec![];
        for bytes in commands.chunks_exact(12) {
            let mut packet = words(bytes);
            let op = packet.next().unwrap();
            let item = tree.items[packet.next().unwrap()];
            let child = packet.next().unwrap();
            let (env, s) = stack.last().map(|(e, s)| (e, s)).unwrap_or((base, scope));
            match (op, item) {
                (1 | 2, X(Expr::Ternary(cond, ..))) => {
                    let e = if op == 1 {
                        self.narrow_true(cond, env, s)
                    } else {
                        self.narrow_false(cond, env, s)
                    };
                    stack.push((e, s.clone()));
                }
                (1 | 2, V(Node::When { cond, .. })) => {
                    let e = if op == 1 {
                        self.narrow_true(cond, env, s)
                    } else {
                        self.narrow_false(cond, env, s)
                    };
                    stack.push((e, s.clone()));
                }
                (3, X(Expr::Let { name, value, .. })) => {
                    stack.push(self.bound(env, s, name, 10, value))
                }
                (3, V(Node::Let { name, value, .. })) => {
                    stack.push(self.bound(env, s, name, 10, value))
                }
                (4, X(Expr::Match { subject, var, .. })) => {
                    stack.push(self.bound(env, s, var, 6, subject))
                }
                (4, V(Node::Match { subject, some, .. })) => {
                    stack.push(self.bound(env, s, &some.0, 6, subject))
                }
                (5, X(Expr::EnumMatch { arms, .. })) => {
                    let mut pair = (env.clone(), s.clone());
                    for k in arms[child - 1].pattern.bindings() {
                        self.bind(&mut pair.0, &mut pair.1, k, 4, None);
                    }
                    stack.push(pair);
                }
                (5, V(Node::MatchArms { arms, .. })) => {
                    let mut pair = (env.clone(), s.clone());
                    for k in arms[child - 1].pattern.bindings() {
                        self.bind(&mut pair.0, &mut pair.1, k, 4, None);
                    }
                    stack.push(pair);
                }
                (6, X(Expr::Arrow { params, .. })) => {
                    let mut pair = (env.clone(), s.clone());
                    for k in params {
                        self.bind(&mut pair.0, &mut pair.1, k, 5, None);
                    }
                    stack.push(pair);
                }
                (
                    7,
                    V(Node::Each {
                        list, var, index, ..
                    }),
                ) => {
                    let mut pair = self.bound(env, s, var, 8, list);
                    if let Some(k) = index {
                        self.bind(&mut pair.0, &mut pair.1, k, 9, None);
                    }
                    stack.push(pair);
                }
                (8, _) => {
                    stack.pop().unwrap();
                }
                (9, V(Node::Use { name, args, .. })) => {
                    let a = &args[child];
                    self.verify(
                        &a.value,
                        Target::Prop {
                            component: name.clone(),
                            prop: a.name.clone(),
                        },
                        env,
                        s,
                    )
                }
                (10, X(Expr::Call(name, args, span))) => {
                    self.targets(0, Some(name), args, *span, env, s, c)
                }
                (11, X(Expr::RecordUpdate { base, fields, span })) => {
                    let shapes = &self.types.shapes;
                    let k = shapes.record_update_shape(*span).or_else(|| {
                        match infer(base, s, shapes) {
                            Ok(Ty::Record(r)) => Some(r),
                            _ => None,
                        }
                    });
                    self.targets(1, k.as_deref(), fields, *span, env, s, c)
                }
                _ => unreachable!(),
            }
        }
        assert!(stack.is_empty());
    }
    fn check_stmts(
        &mut self,
        stmts: &[Stmt],
        env: &mut FactEnv,
        scope: &Scope,
        c: &Component,
        ct: &crate::ComponentTypes,
        outer: &LocalNames,
    ) {
        let (mut sc, mut locals) = (scope.clone(), outer.clone());
        for stmt in stmts {
            let mut key = "";
            let mut body = &[][..];
            let mut inputs = &[][..];
            let kind = match stmt {
                Stmt::Assign { target, expr, .. } => {
                    key = target;
                    inputs = std::slice::from_ref(expr);
                    1
                }
                Stmt::Let { name, expr, .. } => {
                    key = name;
                    inputs = std::slice::from_ref(expr);
                    2
                }
                Stmt::Call {
                    action,
                    args,
                    body: b,
                    ..
                } => {
                    key = action;
                    inputs = args;
                    body = b;
                    3
                }
                Stmt::Command { name, args, .. } => {
                    key = name;
                    inputs = args;
                    4
                }
                Stmt::Send { args, .. } => {
                    inputs = args;
                    5
                }
                Stmt::If { cond, .. } => {
                    inputs = std::slice::from_ref(cond);
                    6
                }
                Stmt::Match { subject, .. } => {
                    inputs = std::slice::from_ref(subject);
                    7
                }
                Stmt::MatchArms { subject, .. } => {
                    inputs = std::slice::from_ref(subject);
                    8
                }
                _ => 0,
            };
            let is_action = c.actions.iter().any(|x| x.name == key);
            let events = ask(
                k::ct_facts_flow,
                &[2, kind, is_action as u32],
                &[],
                "",
                "",
                &[],
            )
            .1;
            let mut arms: Vec<FactEnv> = vec![];
            let state = |k: &str| Target::State {
                component: c.name.clone(),
                state: k.into(),
            };
            for event in events {
                match event {
                    b'E' => {
                        for v in inputs {
                            self.check_expr(v, env, &sc, Some(c))
                        }
                    }
                    b'S' => self.verify(&inputs[0], state(key), env, &sc),
                    b'W' => {
                        env.insert(key.into(), self.eval_fact(&inputs[0], env, &sc));
                    }
                    b'L' => {
                        self.bind(env, &mut sc, key, 10, Some(&inputs[0]));
                        locals.insert(key.into());
                    }
                    b'R' => {
                        for (i, x) in c.states.iter().enumerate() {
                            self.seed(
                                env,
                                &x.name,
                                ct.slots.get(i),
                                Some(state(&x.name)),
                                2,
                                locals.contains(&x.name),
                            )
                        }
                    }
                    b'D' => {
                        for x in &c.derives {
                            self.seed(env, &x.name, None, None, 3, locals.contains(&x.name))
                        }
                    }
                    b'V' => self.targets(2, Some(key), inputs, c.span, env, &sc, Some(c)),
                    b'B' => self.check_stmts(body, env, &sc, c, ct, &locals),
                    b'T' | b'F' => {
                        let Stmt::If {
                            cond,
                            then,
                            otherwise,
                            ..
                        } = stmt
                        else {
                            unreachable!()
                        };
                        let (mut e, block) = if event == b'T' {
                            (self.narrow_true(cond, env, &sc), then)
                        } else {
                            (self.narrow_false(cond, env, &sc), otherwise)
                        };
                        self.check_stmts(block, &mut e, &sc, c, ct, &locals);
                        arms.push(e);
                    }
                    b'M' => {
                        let Stmt::Match {
                            subject,
                            some,
                            none,
                            ..
                        } = stmt
                        else {
                            unreachable!()
                        };
                        let (mut e, inner) = self.bound(env, &sc, &some.0, 7, subject);
                        let mut names = locals.clone();
                        names.insert(some.0.clone());
                        self.check_stmts(&some.1, &mut e, &inner, c, ct, &names);
                        arms.push(e);
                        let mut e = env.clone();
                        self.check_stmts(none, &mut e, &sc, c, ct, &locals);
                        arms.push(e)
                    }
                    b'A' => {
                        let Stmt::MatchArms { arms: items, .. } = stmt else {
                            unreachable!()
                        };
                        for a in items {
                            let (mut e, mut inner, mut names) =
                                (env.clone(), sc.clone(), locals.clone());
                            for b in a.pattern.bindings() {
                                if self.bind(&mut e, &mut inner, b, 4, None) {
                                    names.insert(b.clone());
                                }
                            }
                            self.check_stmts(&a.body, &mut e, &inner, c, ct, &names);
                            arms.push(e)
                        }
                    }
                    b'J' => join_envs_into(env, &arms.iter().collect::<Vec<_>>()),
                    _ => unreachable!(),
                }
            }
        }
    }
    fn fn_param_env(&self, f: &contract_syntax::FnDecl) -> (FactEnv, Scope) {
        let (mut e, mut s) = (FactEnv::new(), Scope::default());
        for (i, p) in f.params.iter().enumerate() {
            let ty = self
                .types
                .shapes
                .fns
                .get(&f.name)
                .and_then(|row| row.0.get(i));
            self.seed(
                &mut e,
                &p.name,
                ty,
                Some(Target::FnParam {
                    func: f.name.clone(),
                    param: p.name.clone(),
                }),
                0,
                false,
            );
            s = scope_with(&s, &p.name, ty.cloned().unwrap_or(Ty::Unit))
        }
        (e, s)
    }
    fn check_fns(&mut self) {
        let fns = &self.file.fns;
        let ret = |f: &contract_syntax::FnDecl| Target::FnRet {
            func: f.name.clone(),
        };
        let (mut pass, mut changed) = (0, false);
        while advance(fns.len(), pass, changed) {
            pass += 1;
            changed = false;
            for f in fns {
                let (env, s) = self.fn_param_env(f);
                let decl = self.by_target.get(&ret(f)).copied();
                let value = match flow(1, None, decl, false, &f.name) {
                    1 => VarFact::from_kind(&decl.unwrap().kind),
                    4 => self.eval_fact(&f.body, &env, &s),
                    _ => unreachable!(),
                };
                changed |= self.fn_summaries.insert(f.name.clone(), value);
            }
        }
        for f in fns {
            let (env, s) = self.fn_param_env(f);
            self.check_expr(&f.body, &env, &s, None);
            self.verify(&f.body, ret(f), &env, &s);
        }
    }
    fn check_component(&mut self, i: usize, c: &Component, s: &Scope) {
        let ct = &self.types.components[i];
        let mut env = FactEnv::new();
        for (j, p) in c.props.iter().enumerate() {
            self.seed(
                &mut env,
                &p.name,
                ct.props.get(j),
                Some(Target::Prop {
                    component: c.name.clone(),
                    prop: p.name.clone(),
                }),
                0,
                false,
            )
        }
        for (j, p) in c.injects.iter().enumerate() {
            self.seed(
                &mut env,
                &p.name,
                ct.props.get(c.props.len() + j),
                None,
                0,
                false,
            )
        }
        for (j, v) in c.states.iter().enumerate() {
            let key = Target::State {
                component: c.name.clone(),
                state: v.name.clone(),
            };
            self.check_expr(&v.expr, &env, s, Some(c));
            self.verify(&v.expr, key.clone(), &env, s);
            self.seed(&mut env, &v.name, ct.slots.get(j), Some(key), 0, false);
        }
        let (mut pass, mut changed) = (0, false);
        while advance(c.derives.len(), pass, changed) {
            pass += 1;
            changed = false;
            for d in &c.derives {
                let v = self.eval_fact(&d.expr, &env, s);
                changed |= env.insert(d.name.clone(), v)
            }
        }
        for d in &c.derives {
            self.check_expr(&d.expr, &env, s, Some(c))
        }
        for (j, a) in c.actions.iter().enumerate() {
            let (mut inner, mut sc, mut locals) = (env.clone(), s.clone(), LocalNames::default());
            for (k, p) in a.params.iter().enumerate() {
                let ty = ct.actions.get(j).and_then(|row| row.get(k));
                let key = Target::ActionParam {
                    component: c.name.clone(),
                    action: a.name.clone(),
                    param: p.name.clone(),
                };
                self.seed(&mut inner, &p.name, ty, Some(key), 0, false);
                locals.insert(p.name.clone());
                sc = scope_with(&sc, &p.name, ty.cloned().unwrap_or(Ty::Unit));
            }
            for r in &a.requires {
                self.check_expr(&r.expr, &inner, &sc, Some(c))
            }
            self.check_stmts(&a.body, &mut inner, &sc, c, ct, &locals)
        }
        self.check_nodes(&c.view, &env, s, c)
    }
}
pub(crate) fn check(
    file: &File,
    types: &Types,
    expanded: &contract_syntax::Expanded,
    refinements: &[ScalarRefinement],
    sink: &mut Sink,
) {
    let mut by_target = Bank::new();
    for r in refinements {
        if let Some(t) = target_ty(file, types, &r.target) {
            let p = [0, io::requirement(&r.kind, io::RAW, false)[0], io::tag(&t)];
            let v = text(
                k::ct_facts_verdict,
                &p,
                &r.target.describe(),
                &describe_kind(&r.kind),
                &t.to_string(),
                "",
            );
            if v.0 != 0 {
                refusal(sink, r.span, v);
                continue;
            }
        }
        by_target.insert(r.target.clone(), r);
    }
    if by_target.is_empty() {
        return;
    }
    check_untrusted_ingress(file, types, &by_target, sink);
    let mut ch = Checker {
        file,
        types,
        by_target,
        fn_summaries: Default::default(),
        sink,
    };
    ch.check_fns();
    if let Some(v) = file.names.vnext() {
        let (e, s) = (FactEnv::new(), Scope::default());
        for a in &v.asserts {
            ch.check_expr(&a.lhs, &e, &s, None);
            if let Some(x) = &a.rhs {
                ch.check_expr(x, &e, &s, None)
            }
        }
        for sc in &v.assert_scenarios {
            for a in &sc.args {
                ch.property(&sc.component, &a.name, &a.value, &e, &s, None)
            }
            if let Some(c) = file.components.iter().find(|c| c.name == sc.component) {
                for step in &sc.steps {
                    if let contract_syntax::ast::vnext::AssertStep::Do { action, args, .. } = step {
                        for a in args {
                            ch.check_expr(a, &e, &s, None)
                        }
                        ch.targets(2, Some(action), args, c.span, &e, &s, Some(c))
                    }
                }
            }
        }
        for ((c, k), x) in &v.prop_defaults {
            ch.property(c, k, x, &e, &s, None)
        }
    }
    for (i, c) in file.components.iter().enumerate() {
        let s = types.component_scope(
            if i == 0 { &expanded.root } else { c },
            &types.components[i],
        );
        ch.check_component(i, c, &s)
    }
}
