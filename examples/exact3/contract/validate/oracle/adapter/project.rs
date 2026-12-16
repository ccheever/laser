use contract_syntax::{Action, BinOp, Expr, Stmt, TemplatePart, TypeExpr, UnOp};
struct Tape {
    cells: Vec<u32>,
    texts: Vec<u8>,
    raw: Vec<u8>,
    // Address of cells[80] minus 80: rows of a request that vl_resume
    // places after an arena that is already in the workspace. Zero for
    // vl_run, which loads the whole tape.
    origin: u32,
}
impl Tape {
    fn new(op: u32) -> Self {
        let mut cells = vec![0; 80];
        cells[64] = op;
        Self {
            cells,
            texts: vec![],
            raw: vec![],
            origin: 0,
        }
    }
    fn at(&mut self, a: u32) -> &mut u32 {
        &mut self.cells[(a - self.origin) as usize]
    }
    fn row(&mut self, data: &[u32]) -> u32 {
        let p = self.origin + u32::try_from(self.cells.len()).unwrap();
        self.cells.extend_from_slice(data);
        p
    }
    fn list(&mut self, it: impl IntoIterator<Item = u32>) -> u32 {
        let a = self.row(&[0]);
        self.cells.extend(it);
        *self.at(a) = self.origin + self.cells.len() as u32 - a - 1;
        a
    }
    fn text(&mut self, s: &str) -> u32 {
        let a = self.row(&[u32::try_from(s.len()).unwrap()]);
        self.cells.resize(self.cells.len() + s.len(), 0);
        self.texts.extend(a.to_le_bytes());
        self.texts.extend(s.as_bytes());
        a
    }
    fn strings<'a>(&mut self, it: impl IntoIterator<Item = &'a str>) -> u32 {
        let ids = it.into_iter().map(|n| self.text(n)).collect::<Vec<_>>();
        self.list(ids)
    }
    fn finish(mut self) -> Vec<u8> {
        self.cells[63] = u32::try_from(self.cells.len() * 4 + self.texts.len()).unwrap();
        let n = u32::try_from(self.cells.len()).unwrap();
        self.cells[0] = 0;
        let mut v = self
            .cells
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect::<Vec<_>>();
        v[..4].copy_from_slice(&n.to_le_bytes());
        v.extend(self.texts);
        v.extend(self.raw);
        v
    }
    fn expr(&mut self, e: &Expr) -> u32 {
        let (tag, x, y) = match e {
            Expr::Number(n, _) => (1, n.to_bits() as u32, (n.to_bits() >> 32) as u32),
            Expr::Str(s, _) => (2, self.text(s), 0),
            Expr::Bool(b, _) => (3, *b as u32, 0),
            Expr::None(_) => (4, 0, 0),
            Expr::Some(..) => (5, 0, 0),
            Expr::Typed(..) => (6, 0, 0),
            Expr::ParseId { .. } => (7, 0, 0),
            Expr::Ident(n, _) => (8, self.text(n), 0),
            Expr::Unary(op, ..) => (9, matches!(op, UnOp::Not) as u32, 0),
            Expr::Binary(op, ..) => (
                10,
                match op {
                    BinOp::Add => 0,
                    BinOp::Sub => 1,
                    BinOp::Mul => 2,
                    BinOp::Div => 3,
                    BinOp::Rem => 4,
                    BinOp::Eq => 5,
                    BinOp::Ne => 6,
                    BinOp::Lt => 7,
                    BinOp::Le => 8,
                    BinOp::Gt => 9,
                    BinOp::Ge => 10,
                    BinOp::And => 11,
                    BinOp::Or => 12,
                },
                0,
            ),
            Expr::Ternary(..) => (11, 0, 0),
            Expr::Call(n, ..) => (12, self.text(n), 0),
            Expr::List(..) => (13, 0, 0),
            Expr::EnumVariant {
                enum_name, variant, ..
            } => (14, self.text(enum_name), self.text(variant)),
            Expr::Template(parts, _) => {
                let parts = parts
                    .iter()
                    .map(|p| match p {
                        TemplatePart::Text(s) => self.text(s),
                        TemplatePart::Expr(_) => 0,
                    })
                    .collect::<Vec<_>>();
                (15, self.list(parts), 0)
            }
            _ => (16, 0, 0),
        };
        let mut children = vec![];
        let mut scopes = vec![];
        for (c, b) in e.scoped_operands() {
            children.push(self.expr(c));
            scopes.push(self.strings(b.iter()));
        }
        let a = self.list(children);
        let b = self.list(scopes);
        self.row(&[tag, x, y, a, b])
    }
    fn exprs(&mut self, es: &[Expr]) -> u32 {
        let xs = es.iter().map(|e| self.expr(e)).collect::<Vec<_>>();
        self.list(xs)
    }
    fn stmts(&mut self, ss: &[Stmt]) -> u32 {
        let mut xs = vec![];
        for s in ss {
            let item = match s {
                Stmt::Let { name, expr, .. } => [1, self.text(name), self.expr(expr), 0, 0],
                Stmt::Assign { target, expr, .. } => [2, self.text(target), self.expr(expr), 0, 0],
                Stmt::If {
                    cond,
                    then,
                    otherwise,
                    ..
                } => [
                    3,
                    0,
                    self.expr(cond),
                    self.stmts(then),
                    self.stmts(otherwise),
                ],
                Stmt::Command { name, args, .. } => [4, self.text(name), self.exprs(args), 0, 0],
                Stmt::Send {
                    target,
                    source,
                    args,
                    ..
                } => [5, self.text(target), self.exprs(args), self.text(source), 0],
                Stmt::Refresh { target, .. } => [6, self.text(target), 0, 0, 0],
                Stmt::Call {
                    action, args, body, ..
                } => [7, self.text(action), self.exprs(args), self.stmts(body), 0],
                Stmt::Match { some, none, .. } => {
                    let arms = [self.stmts(&some.1), self.stmts(none)];
                    [8, 0, 0, self.list(arms), 0]
                }
                Stmt::MatchArms { arms, .. } => {
                    let arms = arms.iter().map(|a| self.stmts(&a.body)).collect::<Vec<_>>();
                    [9, 0, 0, self.list(arms), 0]
                }
                Stmt::More { .. } => [10, 0, 0, 0, 0],
                Stmt::Retry { .. } => [11, 0, 0, 0, 0],
            };
            xs.push(self.row(&item));
        }
        self.list(xs)
    }
    fn action(&mut self, a: &Action) -> u32 {
        let name = self.text(&a.name);
        let params = a
            .params
            .iter()
            .map(|p| {
                let n = self.text(&p.name);
                let ty = match &p.ty {
                    None => 0,
                    Some(TypeExpr::Named(n, _)) => self.text(n),
                    Some(_) => 1,
                };
                self.row(&[n, ty])
            })
            .collect::<Vec<_>>();
        let ps = self.list(params);
        let body = self.stmts(&a.body);
        let reqs = a
            .requires
            .iter()
            .map(|r| self.expr(&r.expr))
            .collect::<Vec<_>>();
        let rs = self.list(reqs);
        self.row(&[name, ps, body, rs])
    }
}
fn plan_input(e: &contract_syntax::Expanded, p: &exact_plan::Plan, sharing: bool) -> Vec<u8> {
    let mut t = Tape::new(0);
    t.cells[65] = sharing as u32;
    t.cells[66] = t.strings(p.strings.iter());
    let types = p
        .types
        .iter()
        .map(|r| {
            t.row(&[
                matches!(r.kind, exact_plan::TypeKind::String) as u32,
                r.fields.len,
            ])
        })
        .collect::<Vec<_>>();
    t.cells[67] = t.list(types);
    let mut slots = vec![];
    let mut derives = vec![];
    let mut resources = vec![];
    let mut mutations = vec![];
    let mut actions = vec![];
    // Names, types, body and write ranges travel as Rust holds them. K
    // resolves them in the order and with the panics of the Rust validator.
    for s in &p.slots {
        slots.push(t.row(&[s.name.0, s.ty.0]));
    }
    for s in &p.derives {
        derives.push(t.row(&[s.name.0, s.body.offset, s.body.len]));
    }
    for s in &p.resources {
        resources.push(t.row(&[s.name.0]));
    }
    for s in &p.mutations {
        mutations.push(t.row(&[s.name.0]));
    }
    for s in &p.actions {
        let w = s.writes;
        actions.push(t.row(&[s.name.0, s.body.offset, s.body.len, w.start, w.len, 0]));
    }
    t.cells[75] = t.list(p.writes.iter().map(|w| w.slot.0));
    t.cells[68] = t.list(slots);
    t.cells[69] = t.list(derives);
    t.cells[70] = t.list(resources);
    t.cells[71] = t.list(mutations);
    t.cells[72] = t.list(actions);
    let mut ds = vec![];
    let mut acts = vec![];
    for d in &e.root.derives {
        let n = t.text(&d.name);
        let x = t.expr(&d.expr);
        ds.push(t.row(&[n, x]));
    }
    for a in &e.root.actions {
        acts.push(t.action(a));
    }
    t.cells[73] = t.list(ds);
    t.cells[74] = t.list(acts);
    t.raw.extend_from_slice(&p.code);
    t.finish()
}
fn report_input(r: &PlanValidationReport, op: u32) -> Vec<u8> {
    let mut t = Tape::new(op);
    let mut rows = vec![];
    for v in &r.verdicts {
        let row = match v {
            BodyVerdict::Validated { body, .. } => [0, t.text(body), 0],
            BodyVerdict::Mismatch { body, detail } => [1, t.text(body), t.text(detail)],
            BodyVerdict::Unknown { body, reason } => [2, t.text(body), t.text(reason)],
        };
        rows.push(t.row(&row));
    }
    t.cells[65] = t.list(rows);
    t.finish()
}
impl Tape {
    // A public NodeId is a usize: low and high words.
    fn id(x: dag::NodeId) -> [u32; 2] {
        let n = x.0 as u64;
        [n as u32, (n >> 32) as u32]
    }
    fn refs(&mut self, ids: &[dag::NodeId]) -> u32 {
        let a = self.list(ids.iter().flat_map(|x| Self::id(*x)));
        *self.at(a) = u32::try_from(ids.len()).unwrap();
        a
    }
    fn dag_node(&mut self, v: &dag::DagNode) -> u32 {
        use dag::DagNode::*;
        let (k, x, y, args) = match v {
            Number(x) => (0, *x as u32, (*x >> 32) as u32, 0),
            Str(s) => (1, self.text(s), 0, 0),
            Bool(b) => (2, *b as u32, 0, 0),
            None => (3, 0, 0, 0),
            Unit => (4, 0, 0, 0),
            Slot(x) => (5, *x, 0, 0),
            Param(x) => (6, *x as u32, 0, 0),
            Derive(x) => (7, *x, 0, 0),
            Resource(x) => (8, *x, 0, 0),
            Some(a) => (9, 0, 0, self.refs(&[*a])),
            Unary(x, a) => (10, *x as u32, 0, self.refs(&[*a])),
            Binary(x, a, b) => (11, *x as u32, 0, self.refs(&[*a, *b])),
            Concat(a, b) => (12, 0, 0, self.refs(&[*a, *b])),
            Ternary(a, b, c) => (13, 0, 0, self.refs(&[*a, *b, *c])),
            StdlibCall(x, args) => (14, *x as u32, 0, self.refs(args)),
            List(args) => (15, 0, 0, self.refs(args)),
            Record(x, args) => (16, *x, 0, self.refs(args)),
            Field(a, x) => (17, *x as u32, 0, self.refs(&[*a])),
        };
        self.row(&[k, x, y, args])
    }
    fn writes(&mut self, m: &std::collections::BTreeMap<u32, dag::NodeId>) -> u32 {
        let rows = m
            .iter()
            .map(|(k, id)| {
                let [lo, hi] = Self::id(*id);
                self.row(&[*k, lo, hi])
            })
            .collect::<Vec<_>>();
        self.list(rows)
    }
    fn obs(&mut self, a: &dag::BodyObs) -> u32 {
        use dag::EffectObs::*;
        let writes = self.writes(&a.writes);
        let rows = a
            .effects
            .iter()
            .map(|(pc, e)| {
                let (k, x, name, vs) = match e {
                    Send(id, n, xs) => (0, *id, self.text(n), self.refs(xs)),
                    Command(n, xs) => (1, 0, self.text(n), self.refs(xs)),
                    Refresh(id) => (2, *id, 0, 0),
                };
                let [lo, hi] = Self::id(*pc);
                self.row(&[lo, hi, k, x, name, vs])
            })
            .collect::<Vec<_>>();
        let fx = self.list(rows);
        let [lo, hi] = Self::id(a.return_val);
        self.row(&[
            lo,
            hi,
            writes,
            fx,
            a.write_allowlist_ok as u32,
        ])
    }
}
