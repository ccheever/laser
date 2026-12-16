use contract_syntax::*;
pub struct Doc {
    pub data: Vec<u8>,
    pub spans: Vec<Span>,
    span_ids: std::collections::HashMap<Span,u32>,
    parent: u32,
}
impl Doc {
    pub fn new() -> Self {
        Self {
            data: vec![0],
            spans: vec![Span::point(1, 1)],
            span_ids: std::collections::HashMap::from([(Span::point(1,1),0)]),
            parent: 0,
        }
    }
    pub fn open(&mut self, t: u8, s: &str, at: Span) {
        let end=self.data.len().checked_add(25).and_then(|v|v.checked_add(s.len()));
        assert!(matches!(end, Some(0..=0xffff_ffff)), "analysis document exceeds ABI limit");
        let offset = u32::try_from(self.data.len()).unwrap();
        // The vector retains first occurrence order, including the sentinel.
        let id = *self.span_ids.entry(at).or_insert_with(|| {
            let next = u32::try_from(self.spans.len()).expect("too many source spans");
            self.spans.push(at);
            next
        });
        self.data.push(t);
        for n in [
            self.parent,
            0,
            id,
            at.line,
            s.len().try_into().unwrap(),
            at.col,
        ] {
            self.data.extend(n.to_le_bytes());
        }
        self.data.extend(s.as_bytes());
        self.parent = offset;
    }
    pub fn close(&mut self) {
        let size = u32::try_from(self.data.len()).unwrap();
        let i = self.parent as usize + 1;
        self.data[i + 4..i + 8].copy_from_slice(&size.to_le_bytes());
        self.parent = u32::from_le_bytes(self.data[i..i + 4].try_into().unwrap());
    }
    pub fn leaf(&mut self, t: u8, s: &str, at: Span) {
        self.open(t, s, at);
        self.close()
    }
    pub fn expr(&mut self, e: &Expr) {
        let at = e.span();
        match e {
            Expr::Number(n, _) => self.open(T_NUMBER, &n.to_string(), at),
            Expr::Bool(n, _) => self.open(T_BOOL, &n.to_string(), at),
            Expr::Str(s, _) => self.open(T_STR, s, at),
            Expr::Ident(s, _) => self.open(T_IDENT, s, at),
            Expr::Member(_, s, _) => self.open(T_MEMBER, s, at),
            Expr::RecordUpdate { .. } => self.open(T_UPDATE, "", at),
            Expr::Call(s, ..) => self.open(T_INVOKE, s, at),
            Expr::NamedArg(s, ..) => self.open(T_NAMED, s, at),
            Expr::Let { name, .. } => self.open(T_LOCAL, name, at),
            Expr::Ternary(..) => self.open(T_TERNARY, "", at),
            Expr::List(..) => self.open(T_LIST, "", at),
            Expr::Template(..) => self.open(T_TEMPLATE, "", at),
            Expr::Typed(_, ty, _) => self.open(T_TYPED, &ty.to_string(), at),
            Expr::Match { .. } => self.open(T_EXPR, "match", at),
            Expr::None(_) => self.open(T_EXPR, "None", at),
            Expr::Some(..) => self.open(T_EXPR, "Some", at),
            Expr::Binary(op, ..) => self.open(
                match op {
                    BinOp::And => T_AND,
                    BinOp::Or => T_OR,
                    BinOp::Eq => T_EQ,
                    BinOp::Add => T_ADD,
                    BinOp::Sub => T_SUB,
                    BinOp::Mul => T_MUL,
                    BinOp::Div => T_DIV,
                    BinOp::Rem => T_MOD,
                    _ => T_BINARY,
                },
                "",
                at,
            ),
            Expr::Unary(op, ..) => {
                self.open(if *op == UnOp::Neg { T_NEG } else { T_UNARY }, "", at)
            }
            _ => self.open(T_EXPR, "", at),
        }
        for (child, binds) in e.scoped_operands() {
            if !binds.is_empty() {
                self.open(T_SCOPE, "", at);
                for n in binds.iter() {
                    self.leaf(T_BIND, n, at)
                }
            }
            self.expr(child);
            if !binds.is_empty() {
                self.close()
            }
        }
        self.close()
    }
    pub fn stmts(&mut self, body: &[Stmt]) {
        for s in body {
            let at = s.span();
            match s {
                Stmt::Let { name, expr, .. } => {
                    self.open(T_LET, name, at);
                    self.expr(expr)
                }
                Stmt::Assign { target, expr, .. } => {
                    self.open(T_ASSIGN, target, at);
                    self.expr(expr)
                }
                Stmt::Send {
                    target,
                    source,
                    args,
                    ..
                } => {
                    self.open(T_SEND, target, at);
                    self.leaf(T_SOURCE, source, at);
                    for e in args {
                        self.expr(e)
                    }
                }
                Stmt::Refresh { target, .. } => self.open(T_REFRESH, target, at),
                Stmt::More { target, .. } => self.open(T_MORE, target, at),
                Stmt::Retry { target, .. } => self.open(T_RETRY, target, at),
                Stmt::Command { name, args, .. } => {
                    self.open(T_COMMAND, name, at);
                    for e in args {
                        self.expr(e)
                    }
                }
                Stmt::Call {
                    action, args, body, ..
                } => {
                    self.open(T_CALL, action, at);
                    self.open(T_ARGS, "", at);
                    for e in args {
                        self.expr(e)
                    }
                    self.close();
                    self.stmts(body)
                }
                Stmt::If {
                    cond,
                    then,
                    otherwise,
                    ..
                } => {
                    self.open(T_IF, "", at);
                    self.expr(cond);
                    for arm in [then, otherwise] {
                        self.open(T_ARM, "", at);
                        self.stmts(arm);
                        self.close()
                    }
                }
                Stmt::Match {
                    subject,
                    some,
                    none,
                    ..
                } => {
                    self.open(T_MATCH, "", at);
                    self.expr(subject);
                    self.open(T_ARM, "", at);
                    self.leaf(T_BIND, &some.0, at);
                    self.stmts(&some.1);
                    self.close();
                    self.open(T_ARM, "", at);
                    self.stmts(none);
                    self.close()
                }
                Stmt::MatchArms {
                    subject,
                    outcome,
                    arms,
                    ..
                } => {
                    self.open(T_ARMS, "", at);
                    self.expr(subject);
                    if let Some(g) = outcome.as_ref().and_then(|o| o.gate.as_ref()) {
                        self.expr(g)
                    }
                    for arm in arms {
                        self.open(T_ARM, "", arm.span);
                        for b in arm.pattern.bindings() {
                            self.leaf(T_BIND, &b, arm.span)
                        }
                        self.stmts(&arm.body);
                        self.close()
                    }
                }
            }
            self.close()
        }
    }
    fn field(&mut self, t: u8, n: &str, e: &Expr) {
        self.open(t, n, e.span());
        self.expr(e);
        self.close()
    }
    fn params(&mut self, ps: &[Param]) {
        for p in ps {
            self.open(T_PARAM, &p.name, p.span);
            if let Some(t) = &p.ty {
                self.leaf(T_TYPE, &t.to_string(), p.span)
            }
            self.close()
        }
    }
    fn attrs(&mut self, attrs: &[Attr]) {
        for a in attrs {
            self.open(T_ATTR, &a.name, a.span);
            self.expr(&a.value);
            self.close()
        }
    }
    fn nodes(&mut self, nodes: &[Node]) {
        for n in nodes {
            let at = n.span();
            match n {
                Node::Element {
                    tag,
                    positional,
                    attrs,
                    children,
                    ..
                } => {
                    self.open(T_ELT, tag, at);
                    for e in positional {
                        self.expr(e)
                    }
                    self.attrs(attrs);
                    self.nodes(children)
                }
                Node::Use {
                    name,
                    args,
                    children,
                    ..
                } => {
                    self.open(T_USE, name, at);
                    self.attrs(args);
                    self.nodes(children)
                }
                Node::When {
                    cond,
                    then,
                    otherwise,
                    ..
                } => {
                    self.open(T_WHEN, "", at);
                    self.expr(cond);
                    self.nodes(then);
                    self.nodes(otherwise)
                }
                Node::Each {
                    var,
                    index,
                    list,
                    key,
                    body,
                    ..
                } => {
                    self.open(T_LOOP, var, at);
                    self.expr(list);
                    self.leaf(T_BIND, var, at);
                    if let Some(i) = index {
                        self.leaf(T_BIND, i, at)
                    }
                    self.expr(key);
                    self.nodes(body)
                }
                Node::Match {
                    subject,
                    some,
                    none,
                    ..
                } => {
                    self.open(T_MATCHVIEW, "", at);
                    self.expr(subject);
                    self.open(T_SCOPE, "", at);
                    self.leaf(T_BIND, &some.0, at);
                    self.nodes(&some.1);
                    self.close();
                    self.nodes(none)
                }
                Node::MatchArms {
                    subject,
                    outcome,
                    arms,
                    ..
                } => {
                    self.open(T_MATCHVIEW, "", at);
                    self.expr(subject);
                    if let Some(g) = outcome.as_ref().and_then(|o| o.gate.as_ref()) {
                        self.expr(g)
                    }
                    for arm in arms {
                        self.open(T_SCOPE, "", at);
                        for b in arm.pattern.bindings() {
                            self.leaf(T_BIND, &b, at)
                        }
                        self.nodes(&arm.body);
                        self.close()
                    }
                }
                Node::Let {
                    name, value, body, ..
                } => {
                    self.open(T_LETVIEW, name, at);
                    self.expr(value);
                    self.leaf(T_BIND, name, at);
                    self.nodes(body)
                }
                Node::WithStyle { attrs, body, .. } => {
                    self.open(T_VIEW, "", at);
                    self.attrs(attrs);
                    self.nodes(body)
                }
                Node::Section {
                    attrs, when, body, ..
                } => {
                    self.open(T_VIEW, "", at);
                    self.attrs(attrs);
                    if let Some(e) = when {
                        self.expr(e)
                    }
                    self.nodes(body)
                }
                _ => self.open(T_CHILD, "", at),
            }
            self.close()
        }
    }
    pub fn checked(ck: &contract_types::Checked<'_>) -> Self {
        use contract_types::Ty;
        let mut d = Self::expanded(ck.file, &ck.expanded);
        d.parent = 1;
        for ct in &ck.types.components {
            let at = Span::point(1, 1);
            d.open(T_TYPE, &ct.name, at);
            for (tag, vec) in [
                (T_PROP, &ct.props),
                (T_STATE, &ct.slots),
                (T_DERIVE, &ct.derives),
                (T_RESOURCE, &ct.resources),
                (T_MUTATION, &ct.mutations),
            ] {
                for t in vec {
                    let ty = t.to_string();
                    d.leaf(
                        tag,
                        if matches!(t, Ty::Action(_)) {
                            "action"
                        } else if t == &Ty::Unknown {
                            ""
                        } else {
                            &ty
                        },
                        at,
                    )
                }
            }
            for params in &ct.actions {
                d.open(T_ACTION, "", at);
                for t in params {
                    let s = t.to_string();
                    d.leaf(T_PARAM, if *t == Ty::Unknown { "" } else { &s }, at)
                }
                d.close()
            }
            d.close()
        }
        // Keep the full declared table. K resolves each member path.
        for shape in &ck.file.shapes {
            d.open(T_SHAPE, &shape.name, shape.span);
            for field in &shape.fields {
                d.open(T_FIELD, &field.name, field.span);
                d.leaf(T_TYPE, &field.ty.to_string(), field.span);
                d.close();
            }
            d.close();
        }
        d.close();
        d
    }
    pub fn component(&mut self, t: u8, c: &Component) {
        self.open(t, &c.name, c.span);
        for p in &c.props {
            self.leaf(T_PROP, &p.name, p.span)
        }
        for p in &c.injects {
            self.leaf(T_INJECT, &p.name, p.span)
        }
        for p in &c.provides {
            self.open(T_PROVIDE, &p.name, p.span);
            self.expr(&p.expr);
            self.close()
        }
        for p in &c.persist {
            self.leaf(T_PERSIST, &p.name, p.span)
        }
        for s in &c.states {
            self.field(T_STATE, &s.name, &s.expr)
        }
        for s in &c.derives {
            self.field(T_DERIVE, &s.name, &s.expr)
        }
        for m in &c.mutations {
            self.open(T_MUTATION, &m.name, m.span);
            if m.mode == MutationMode::Queue {
                self.leaf(T_QUEUE, "", m.span)
            }
            if m.mode == MutationMode::Parallel {
                self.leaf(T_PARALLEL, "", m.span)
            }
            if let Some((n, s)) = &m.then {
                self.leaf(T_THEN, n, *s)
            }
            for (n, s) in &m.refreshes {
                self.leaf(T_REFRESHES, n, *s)
            }
            self.close()
        }
        for r in &c.resources {
            self.open(T_RESOURCE, &r.name, r.span);
            self.leaf(T_SOURCE, &r.source, r.span);
            if r.keep {
                self.leaf(T_KEEP, "", r.span)
            }
            self.open(T_ARGS, "", r.span);
            if let Some(z) = &r.pages {
                self.leaf(T_BIND, &z.cursor, z.span)
            }
            if let Some(z) = &r.each {
                self.leaf(T_BIND, &z.item, z.span)
            }
            for a in &r.args {
                self.field(T_ARG, "", a)
            }
            self.close();
            if let Some(e) = &r.gate {
                self.field(T_GATE, "gate", e)
            }
            if let Some(z) = &r.pages {
                self.open(T_PAGE, "", z.span);
                self.leaf(T_BIND, &z.page, z.span);
                if let Some(n) = &z.prev {
                    self.leaf(T_BIND, n, z.span)
                }
                self.expr(&z.next);
                self.close()
            }
            if let Some(z) = &r.each {
                self.open(T_EACH, "", z.span);
                self.expr(&z.list);
                self.leaf(T_BIND, &z.item, z.span);
                if let Some(k) = &z.key {
                    self.expr(k)
                }
                self.close()
            }
            self.close()
        }
        for t in &c.tasks {
            self.open(T_TASK, &t.name, t.span);
            if t.kind == TaskKind::Change {
                self.leaf(T_CHANGE, "", t.span)
            }
            self.leaf(T_TIMER, &t.timer.1, t.timer.2);
            if let Some(e) = &t.gate {
                self.field(T_GATE, "gate", e)
            }
            if let Some(e) = &t.key {
                self.field(T_GATE, "key", e)
            }
            self.close()
        }
        for q in &c.sequences {
            self.open(T_SEQUENCE, &q.name, q.span);
            if let Some((n, s)) = &q.ended {
                self.leaf(T_TIMER, n, *s)
            }
            if let Some(e) = &q.gate {
                self.field(T_GATE, "gate", e)
            }
            if let Some(e) = &q.key {
                self.field(T_GATE, "key", e)
            }
            self.field(T_OPTION, "tracks", &q.tracks);
            for (n, e, _) in &q.options {
                self.field(T_OPTION, n, e)
            }
            self.close()
        }
        for tool in &c.tools {
            self.leaf(T_TARGET, &tool.action.0, c.span)
        }
        for a in &c.actions {
            self.open(T_ACTION, &a.name, a.span);
            self.params(&a.params);
            self.stmts(&a.body);
            self.close()
        }
        self.open(T_VIEW, "", c.span);
        self.nodes(&c.view);
        self.close();
        self.close()
    }
    pub fn functions(&mut self, fns: &[FnDecl]) {
        for fun in fns {
            self.open(T_FUNCTION, &fun.name, fun.span);
            self.params(&fun.params);
            self.expr(&fun.body);
            self.leaf(T_TYPE, &fun.ret.to_string(), fun.span);
            self.close()
        }
    }
    pub fn start(f: &File) -> Self {
        let mut d = Self::new();
        d.open(255, "", Span::point(1, 1));
        if let Some(r) = &f.routes {
            d.leaf(T_ROUTES, &r.slot, r.span)
        }
        if let Some(r) = &f.theme {
            d.leaf(T_THEME, "", r.span)
        }
        if let Some(r) = f.app_decl() {
            use contract_syntax::ast::vnext::AppCapability::*;
            d.open(T_APP, &r.root, r.span);
            for cap in &r.capabilities {
                match cap {
                    Http(n, s) => d.leaf(T_HTTP, n, *s),
                    Named(n, s) => d.leaf(T_CAP, n, *s),
                    Routes(s) => d.leaf(T_ROUTES, "routes", *s),
                    Timers(s) => d.leaf(T_TIMER, "timers", *s),
                    Storage(s) => d.leaf(T_PERSIST, "storage", *s),
                }
            }
            d.close()
        }
        for m in &f.modules {
            d.open(T_MODULE, &m.name, m.span);
            if let Some(n) = &m.handler {
                d.leaf(T_TARGET, n, m.span)
            }
            let kind = match m.kind {
                ModuleKind::Source => T_SOURCE,
                ModuleKind::Send => T_SEND,
                ModuleKind::Event => T_EVENT,
            };
            d.leaf(kind, "", m.span);
            d.close()
        }
        for c in f.collections() {
            d.leaf(T_COLLECTION, &c.name, c.span)
        }
        for source in &f.sources {
            d.open(T_SOURCE, &source.name, source.span);
            for l in &source.lines {
                d.open(T_LINE, &l.key, l.span);
                if let Some(SourceWord::Quoted(n) | SourceWord::Bare(n)) = l.words.first() {
                    d.leaf(T_URL, n, l.span)
                }
                d.close()
            }
            d.close()
        }
        d.functions(&f.fns);
        for c in &f.components {
            d.component(T_COMPONENT, c)
        }
        d
    }
    pub fn file(f: &File) -> Self {
        let mut d = Self::start(f);
        d.close();
        d
    }
    pub fn expanded(f: &File, e: &Expanded) -> Self {
        let mut d = Self::start(f);
        d.component(T_ROOT, &e.root);
        for owner in &e.owners {
            d.open(T_SLOT, "", e.root.span);
            d.leaf(match owner {
                Owner::Arm { .. } => T_ARM,
                Owner::Instance => T_COMPONENT,
                Owner::Root => T_ROOT,
            }, "", e.root.span);
            d.close()
        }
        if !e.unexpanded.is_empty() {
            let (called, _) = contract_syntax::inline::calls::expand_file(f);
            for c in called.components.iter().skip(1) {
                d.component(T_RETAINED, c)
            }
            for n in &e.unexpanded {
                d.leaf(T_TARGET, n, Span::point(1, 1))
            }
        }
        d.close();
        d
    }
}
#[path = "tags.rs"]
mod tags;
use tags::*;
impl Doc {
    pub fn properties(c: &Component, fns: &[FnDecl], ps: &[PropertyDecl]) -> Self {
        let mut d = Self::new();
        d.open(255, "", Span::point(1, 1));
        d.functions(fns);
        d.component(T_ROOT, c);
        d.close();
        d.add_properties(ps);
        d
    }
    pub fn add_properties(&mut self, ps: &[PropertyDecl]) {
        self.parent = 1;
        for p in ps {
            self.open(T_PROPERTY, &p.name, p.span);
            match &p.kind {
                PropertyKind::After(n) => self.leaf(T_AFTER, n, p.span),
                PropertyKind::Clock => self.leaf(T_CLOCK, "", p.span),
                _ => self.leaf(T_RAW, "", p.span),
            }
            for l in &p.lines {
                let at = l.span;
                match &l.form {
                    PropertyForm::OnlyWrites(ns) => {
                        self.open(T_ONLY, "", at);
                        for n in ns {
                            self.leaf(T_WRITE, n, at)
                        }
                        self.close()
                    }
                    PropertyForm::Hold { name, test } => {
                        self.open(T_HOLD, name, at);
                        match test {
                            PropertyTest::In(vs) => {
                                self.open(T_SET, "", at);
                                for v in vs {
                                    self.value(v, at)
                                }
                                self.close()
                            }
                            PropertyTest::Stays(v) => {
                                self.open(T_STAYS, "", at);
                                self.value(v, at);
                                self.close()
                            }
                            PropertyTest::Whole => self.leaf(T_WHOLE, "", at),
                            _ => self.leaf(T_RAW, "", at),
                        }
                        self.close()
                    }
                    PropertyForm::Expr(_) => self.leaf(T_EXPR, "", at),
                    PropertyForm::Command { name, .. } => self.leaf(T_COMMAND, name, at),
                }
            }
            self.close()
        }
        self.close()
    }
    fn value(&mut self, v: &PropertyValue, at: Span) {
        use PropertyValue::*;
        match v {
            Number(n) => self.leaf(T_NUMBER, &n.to_string(), at),
            String(n) => self.leaf(T_STR, n, at),
            Bool(n) => self.leaf(T_BOOL, &n.to_string(), at),
            None => self.leaf(T_VALUE, "None", at),
            Some => self.leaf(T_VALUE, "Some", at),
            EmptyList => self.leaf(T_VALUE, "EmptyList", at),
        }
    }
    pub fn surfaces(f: &File, m: &std::collections::BTreeMap<String, Vec<String>>) -> Self {
        let mut d = Self::start(f);
        let at = Span::point(1, 1);
        for (name, fields) in m {
            d.open(T_ALLOW, name, at);
            for n in fields {
                d.leaf(T_PARAM, n, at)
            }
            d.close()
        }
        d.close();
        d
    }
}
pub type Bound =
    std::collections::BTreeMap<String, std::collections::BTreeMap<String, Vec<String>>>;
impl Doc {
    pub fn chord(s: &str) -> Self {
        let mut d = Self::new();
        d.open(T_STR, s, Span::point(1, 1));
        d.close();
        d
    }
    pub fn world(f: &File, m: &Bound) -> Self {
        let mut d = Self::start(f);
        let at = Span::point(1, 1);
        for (surface, keys) in m {
            d.open(T_ALLOW, surface, at);
            for (code, names) in keys {
                d.open(T_EVENT, code, at);
                for n in names {
                    d.leaf(T_ACTION, n, at)
                }
                d.close()
            }
            d.close()
        }
        d.close();
        d
    }
}
