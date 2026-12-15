use contract_syntax::{Expr, File, Node, Stmt, TypeExpr};
use exact_plan::Value;
use std::collections::{BTreeMap, BTreeSet};
/// Static result of checking the four D2a symmetry guards on an app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymmetryReport {
    /// Distinct `Id<Entity>` tags declared anywhere in the app.
    pub entities: BTreeSet<String>,
    /// Guards that failed (empty iff all four guards hold and `entities` is non-empty).
    pub disabled_reasons: Vec<String>,
}

/// Typed value tree whose `Id<Entity>` leaves are tagged with their entity name
/// so state-only orbit canonicalization renames ONLY opaque IDs while preserving
/// every non-ID value and every equality relation (`a == b` vs `a != b`).
#[derive(Clone, Debug, PartialEq)]
pub enum OrbitValue {
    /// An opaque identifier `(entity, canonical_string_spelling)`.
    Id { entity: String, spelling: String },
    /// Ordinary non-ID scalar or structured runtime value.
    Plain(Value),
    /// Option containing an orbit value.
    Option(Option<Box<OrbitValue>>),
    /// Ordered list of orbit values.
    List(Vec<OrbitValue>),
    /// Record / tagged enum of orbit values.
    Record(Vec<OrbitValue>),
}

/// Complete state slice canonicalized jointly by `OrbitCanonicalizer`:
/// slots, URL route parameters, pending/retired requests, and queued world events.
#[derive(Clone, Debug, PartialEq)]
pub struct OrbitState {
    pub slots: Vec<OrbitValue>,
    pub url_params: Vec<(String, OrbitValue)>,
    pub requests: Vec<(String, Vec<OrbitValue>)>,
    pub world_events: Vec<(String, Vec<OrbitValue>)>,
}

/// Canonical orbit representative produced by [`canonicalize_orbit`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrbitRepresentative {
    pub digest: [u8; 32],
    pub bytes: Vec<u8>,
    /// Distinct live IDs canonicalized per entity (`k` bound).
    pub distinct_ids: BTreeMap<String, usize>,
    /// Total ID occurrences stored across the canonicalized state (`N` bound).
    pub stored_ids: usize,
}

impl SymmetryReport {
    pub fn eligible(&self) -> bool {
        vfy::vfy_eligible(
            self.entities.len() as u64,
            self.disabled_reasons.len() as u64,
        )
        .unwrap()
    }
}
struct Scan {
    job: [u64; 7],
    entities: BTreeSet<String>,
}
impl Scan {
    fn ty(&mut self, t: &TypeExpr) {
        let tag = match t {
            TypeExpr::Id(..) => 1,
            TypeExpr::Option(..) => 2,
            TypeExpr::List(..) => 3,
            TypeExpr::BoundedList(..) => 4,
            TypeExpr::Action(Some(_), _) => 5,
            _ => 0,
        };
        match (vfy::vfy_sym_visit(1, tag).unwrap(), t) {
            (0, _) => (),
            (1, TypeExpr::Id(s, ..)) => {
                self.entities.insert(s.clone());
            }
            (2, TypeExpr::Option(a, _) | TypeExpr::List(a, _) | TypeExpr::BoundedList(a, ..)) => {
                self.ty(a)
            }
            (3, TypeExpr::Action(Some(args), _)) => {
                for a in args {
                    self.ty(a)
                }
            }
            _ => unreachable!(),
        }
    }
    fn event(&mut self, op: u32, name: &str) -> u32 {
        vfy::vfy_sym_event(&mut self.job, op, name.as_bytes(), &[], 0, false, false).unwrap()
    }
    fn expr(&mut self, e: &Expr) {
        for node in e.walk() {
            match node {
                Expr::ParseId { .. } => {
                    self.event(3, "");
                }
                Expr::Member(_, name, _) => {
                    self.event(6, name);
                }
                Expr::Call(name, args, _) => {
                    if self.event(4, name) == 2 {
                        for (i, a) in args.iter().enumerate() {
                            let value = if let Expr::Str(s, _) = a {
                                Some(s.as_bytes())
                            } else {
                                None
                            };
                            vfy::vfy_sym_event(
                                &mut self.job,
                                5,
                                name.as_bytes(),
                                value.unwrap_or_default(),
                                i as u32,
                                value.is_some(),
                                matches!(a, Expr::Number(..)),
                            )
                            .unwrap();
                        }
                    }
                }
                _ => (),
            }
        }
    }
    fn stmts(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            let tag = match stmt {
                Stmt::Let { .. } => 1,
                Stmt::Assign { .. } => 2,
                Stmt::Command { .. } => 3,
                Stmt::Send { .. } => 4,
                Stmt::Call { .. } => 5,
                Stmt::If { .. } => 6,
                Stmt::Match { .. } => 7,
                Stmt::MatchArms { .. } => 8,
                _ => 0,
            };
            let requests = vfy::vfy_sym_visit(2, tag).unwrap();
            if requests & 1 != 0 {
                self.expr(match stmt {
                    Stmt::Let { expr, .. } | Stmt::Assign { expr, .. } => expr,
                    Stmt::If { cond, .. } => cond,
                    Stmt::Match { subject, .. } | Stmt::MatchArms { subject, .. } => subject,
                    _ => unreachable!(),
                });
            }
            if requests & 2 != 0 {
                let args = match stmt {
                    Stmt::Command { args, .. }
                    | Stmt::Send { args, .. }
                    | Stmt::Call { args, .. } => args,
                    _ => unreachable!(),
                };
                for a in args {
                    self.expr(a)
                }
            }
            if requests & 4 != 0 {
                self.stmts(match stmt {
                    Stmt::Call { body, .. } => body,
                    Stmt::If { then, .. } => then,
                    Stmt::Match { some, .. } => &some.1,
                    _ => unreachable!(),
                })
            }
            if requests & 8 != 0 {
                self.stmts(match stmt {
                    Stmt::If { otherwise, .. } => otherwise,
                    Stmt::Match { none, .. } => none,
                    _ => unreachable!(),
                })
            }
            if requests & 16 != 0 {
                let Stmt::MatchArms { arms, .. } = stmt else {
                    unreachable!()
                };
                for a in arms {
                    self.stmts(&a.body)
                }
            }
        }
    }
}
pub fn analyze_file(
    file: &File,
    world_equivariant: bool,
    reaches_store_collection: bool,
) -> SymmetryReport {
    let mut s = Scan {
        job: [0; 7],
        entities: BTreeSet::new(),
    };
    assert_eq!(
        vfy::vfy_sym_event(
            &mut s.job,
            0,
            &[],
            &[],
            0,
            world_equivariant,
            reaches_store_collection
        )
        .unwrap(),
        1
    );
    for i in 0.. {
        match vfy::vfy_sym_visit(0, i).unwrap() {
            0 => break,
            1 => {
                for shape in &file.shapes {
                    for f in &shape.fields {
                        s.ty(&f.ty)
                    }
                }
            }
            2 => {
                for e in &file.enums {
                    for v in &e.variants {
                        for f in &v.fields {
                            s.ty(&f.ty)
                        }
                    }
                }
            }
            3 => {
                for src in &file.sources {
                    s.ty(&src.shape);
                    for ty in src.params.iter().filter_map(|p| p.ty.as_ref()) {
                        s.ty(ty)
                    }
                }
            }
            4 => {
                for f in &file.fns {
                    s.ty(&f.ret);
                    for ty in f.params.iter().filter_map(|p| p.ty.as_ref()) {
                        s.ty(ty)
                    }
                }
            }
            5 => {
                for c in &file.components {
                    for ty in c
                        .props
                        .iter()
                        .chain(&c.injects)
                        .filter_map(|p| p.ty.as_ref())
                    {
                        s.ty(ty)
                    }
                    for a in &c.actions {
                        for ty in a.params.iter().filter_map(|p| p.ty.as_ref()) {
                            s.ty(ty)
                        }
                    }
                    for r in &c.resources {
                        s.ty(&r.shape)
                    }
                    for m in &c.mutations {
                        s.ty(&m.shape)
                    }
                }
            }
            6 => {
                if let Some(routes) = &file.routes {
                    for r in &routes.rows {
                        s.event(1, &r.pattern);
                    }
                }
            }
            7 => {
                for f in &file.fns {
                    s.expr(&f.body)
                }
            }
            8 => {
                for c in &file.components {
                    for b in c.states.iter().chain(&c.derives).chain(&c.provides) {
                        s.expr(&b.expr)
                    }
                    for r in &c.resources {
                        s.event(2, &r.source);
                        for a in &r.args {
                            s.expr(a)
                        }
                        if let Some(g) = &r.gate {
                            s.expr(g)
                        }
                    }
                    for a in &c.actions {
                        s.stmts(&a.body)
                    }
                    for n in Node::walk(&c.view) {
                        for e in n.exprs() {
                            s.expr(e)
                        }
                    }
                }
            }
            _ => unreachable!(),
        }
    }
    let mut disabled_reasons = Vec::new();
    for i in 0..6 {
        let mut buf = [0; 192];
        let n = vfy::vfy_reason(&s.job, i, &mut buf).unwrap() as usize;
        if n != 0 {
            disabled_reasons.push(std::str::from_utf8(&buf[..n]).unwrap().into());
        }
    }
    SymmetryReport {
        entities: s.entities,
        disabled_reasons,
    }
}

#[derive(Default)]
pub(super) struct View {
    pub data: Vec<u8>,
    pub rows: Vec<u32>,
}
impl View {
    fn row(&mut self, tag: u32, name: &str, spelling: &str, number: u64) {
        let start = self.data.len().try_into().unwrap();
        self.data.extend(name.as_bytes());
        let mid = self.data.len().try_into().unwrap();
        self.data.extend(spelling.as_bytes());
        self.rows.extend([
            tag,
            start,
            mid,
            self.data.len().try_into().unwrap(),
            number as u32,
            (number >> 32) as u32,
        ]);
    }
    fn scalar(&mut self, tag: u32, n: u64) {
        self.row(tag, "", "", n)
    }
    fn plain(&mut self, v: &Value) {
        match v {
            Value::Unit => self.scalar(9, 0),
            Value::Bool(b) => self.scalar(10, (*b).into()),
            Value::Number(n) => self.scalar(11, n.to_bits()),
            Value::InlineStr(_) | Value::HeapStr(_) => self.row(12, v.as_str().unwrap(), "", 0),
            Value::Option(None) => self.scalar(13, 0),
            Value::Option(Some(v)) => {
                self.scalar(14, 0);
                self.plain(v)
            }
            Value::List(v) => {
                self.scalar(15, v.len() as u64);
                for x in v.iter() {
                    self.plain(x)
                }
            }
            Value::Record(v) => {
                self.scalar(16, v.len() as u64);
                for x in v.iter() {
                    self.plain(x)
                }
            }
        }
    }
    fn value(&mut self, v: &OrbitValue) {
        match v {
            OrbitValue::Id { entity, spelling } => self.row(3, entity, spelling, 0),
            OrbitValue::Plain(v) => {
                self.scalar(4, 0);
                self.plain(v)
            }
            OrbitValue::Option(None) => self.scalar(5, 0),
            OrbitValue::Option(Some(v)) => {
                self.scalar(6, 0);
                self.value(v)
            }
            OrbitValue::List(items) | OrbitValue::Record(items) => {
                self.scalar(
                    if matches!(v, OrbitValue::List(_)) {
                        7
                    } else {
                        8
                    },
                    items.len() as u64,
                );
                for x in items {
                    self.value(x)
                }
            }
        }
    }
    pub fn new(state: &OrbitState) -> Self {
        let mut v = View::default();
        v.scalar(0, state.slots.len() as u64);
        for s in &state.slots {
            v.value(s)
        }
        v.scalar(0, state.url_params.len() as u64);
        for (k, s) in &state.url_params {
            v.row(1, k, "", 0);
            v.value(s)
        }
        for entries in [&state.requests, &state.world_events] {
            v.scalar(0, entries.len() as u64);
            for (name, args) in entries {
                v.row(2, name, "", args.len() as u64);
                for a in args {
                    v.value(a)
                }
            }
        }
        v
    }
}
pub fn canonicalize_orbit(state: &OrbitState) -> OrbitRepresentative {
    let view = View::new(state);
    let mut table = vec![0; view.rows.len() / 3];
    let mut counts = [0; 2];
    let mut bytes = vec![0; 16 + view.rows.len() * 2 + view.data.len()];
    let mut digest = [0; 32];
    loop {
        match vfy::vfy_orbit(
            &view.data,
            &view.rows,
            &mut table,
            &mut counts,
            &mut bytes,
            &mut digest,
        )
        .unwrap()
        {
            1 => bytes.resize(counts[0] as usize, 0),
            2 => break,
            _ => unreachable!(),
        }
    }
    bytes.truncate(counts[0] as usize);
    let mut distinct_ids = BTreeMap::new();
    for (row, entry) in view.rows.chunks_exact(6).zip(table.chunks_exact(2)) {
        if entry[1] != 0 {
            let entity = std::str::from_utf8(&view.data[row[1] as usize..row[2] as usize]).unwrap();
            distinct_ids.insert(entity.to_owned(), entry[1] as usize);
        }
    }
    OrbitRepresentative {
        digest,
        bytes,
        distinct_ids,
        stored_ids: counts[1] as usize,
    }
}
impl OrbitRepresentative {
    pub fn receipt_scope(&self) -> String {
        let mut names = Vec::new();
        let mut ends = Vec::new();
        let mut counts = Vec::new();
        for (name, &n) in &self.distinct_ids {
            names.extend(name.as_bytes());
            ends.push(names.len().try_into().unwrap());
            counts.push(n as u64);
        }
        let mut buf = vec![0; 192 + names.len() + ends.len() * 6];
        let n =
            vfy::vfy_orbit_scope(&names, &ends, &counts, self.stored_ids as u64, &mut buf).unwrap();
        assert!(n > 0 && n <= buf.len() as u64);
        buf.truncate(n as usize);
        String::from_utf8(buf).unwrap()
    }
}
