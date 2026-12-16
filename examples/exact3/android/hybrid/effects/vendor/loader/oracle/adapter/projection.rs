use exact_plan::{
    launch_set::{Launch, LaunchRow},
    Plan, Value,
};
pub struct Projection {
    pub s: Vec<u8>,
    pub v: Vec<u32>,
    pub guards: Vec<u32>,
    pub nodes: Vec<u32>,
    pub gate: u32,
    pub args: u32,
    pub resources: Vec<u32>,
}
impl Projection {
    fn span(&mut self, s: &str) -> [u32; 2] {
        let at = u32::try_from(self.s.len()).expect("length exceeds K slice width");
        self.s.extend(s.as_bytes());
        [
            at,
            u32::try_from(self.s.len()).expect("length exceeds K slice width"),
        ]
    }
    fn node(&mut self, tag: u32, a: u32, b: u32, c: u32, name: &str) -> u32 {
        let [start, end] = self.span(name);
        let id = u32::try_from(self.nodes.len()).expect("length exceeds K slice width");
        self.nodes
            .extend([tag, a, b, c, start, end, 0, 0, 0, 0, 0, 0]);
        id
    }
    fn value(&mut self, v: &Value, name: &str) -> u32 {
        match v {
            Value::Number(n) => self.node(
                2,
                u32::from_le_bytes(n.to_le_bytes()[..4].try_into().unwrap()),
                u32::from_le_bytes(n.to_le_bytes()[4..].try_into().unwrap()),
                0,
                name,
            ),
            Value::Bool(b) => self.node(1, *b as u32, 0, 0, name),
            Value::Unit => self.node(6, 0, 0, 0, name),
            Value::Option(None) => self.node(4, 0, 0, 0, name),
            Value::Option(Some(inner)) => {
                let a = self.value(inner, "");
                self.node(5, a, 0, 0, name)
            }
            Value::List(items) | Value::Record(items) => {
                let mut first = 0;
                for child in items.as_slice().iter().rev() {
                    let i = self.value(child, "");
                    self.nodes[i as usize + 6] = first;
                    first = i;
                }
                self.node(
                    if matches!(v, Value::List(_)) { 8 } else { 7 },
                    first,
                    0,
                    0,
                    name,
                )
            }
            _ => {
                let [a, b] = self.span(v.as_str().unwrap());
                self.node(3, a, b, 0, name)
            }
        }
    }
    fn fields(&mut self, args: &[(String, Launch)], name: &str) -> u32 {
        let mut first = 0;
        for (k, v) in args.iter().rev() {
            let i = self.term(v, k);
            self.nodes[i as usize + 6] = first;
            first = i;
        }
        self.node(20, first, 0, 0, name)
    }
    fn term(&mut self, t: &Launch, name: &str) -> u32 {
        let (tag, a, b, c) = match t {
            Launch::Literal(v) => return self.value(v, name),
            Launch::RouteName => (10, 0, 0, 0),
            Launch::Param(i) => (11, *i as u32, 0, 0),
            Launch::Query(s) => {
                let [a, b] = self.span(s);
                (12, a, b, 0)
            }
            Launch::Eq(a, b) => (13, self.term(a, ""), self.term(b, ""), 0),
            Launch::Not(a) => (14, self.term(a, ""), 0, 0),
            Launch::If(a, b, c) => (15, self.term(a, ""), self.term(b, ""), self.term(c, "")),
            Launch::Record(fields) => return self.fields(fields, name),
            Launch::OptSome(a) => (21, self.term(a, ""), 0, 0),
        };
        self.node(tag, a, b, c, name)
    }
    pub fn new(plan: &Plan, row: &LaunchRow) -> Self {
        let mut p = Self {
            s: vec![],
            v: vec![0; 4 + plan.routes.len() * 9],
            guards: vec![],
            nodes: vec![0; 12],
            gate: 0,
            args: 0,
            resources: vec![],
        };
        p.v[0] = u32::try_from(plan.routes.len()).expect("length exceeds K slice width");
        p.v[3] = plan.router.is_some() as u32;
        for (i, r) in plan.routes.iter().enumerate() {
            let at = 4 + 9 * i;
            let name = p.span(plan.str(r.name));
            let pat = p.span(plan.str(r.pattern));
            let pages = pages(plan, r);
            let start = u32::try_from(p.v.len()).expect("length exceeds K slice width");
            p.v[at..at + 9].copy_from_slice(&[
                name[0],
                name[1],
                pat[0],
                pat[1],
                r.parent.map_or(u32::MAX, |q| {
                    u32::try_from(q.0).expect("K index out of range")
                }),
                r.tab as u32,
                r.notfound as u32,
                start,
                pages.as_ref().map_or(u32::MAX, |v| {
                    u32::try_from(v.len()).expect("length exceeds K slice width")
                }),
            ]);
            for v in pages.into_iter().flatten() {
                let text = p.span(&v);
                p.v.extend(text);
            }
        }
        p.v[1] = u32::try_from(p.v.len()).expect("length exceeds K slice width");
        p.v[2] = u32::try_from(plan.query_params.len()).expect("length exceeds K slice width");
        for q in &plan.query_params {
            let text = p.span(plan.str(q.name));
            p.v.extend(text);
        }
        for g in &plan.route_guards {
            p.guards.extend([
                u32::try_from(g.route.0).expect("K index out of range"),
                u32::MAX,
            ]);
            for r in resources(plan, g) {
                p.guards
                    .extend([u32::try_from(g.route.0).expect("K index out of range"), r]);
            }
        }
        for r in &plan.resources {
            let text = p.span(plan.str(r.name));
            p.resources.extend(text);
        }
        p.gate = p.term(&row.gate, "");
        p.args = p.fields(&row.args, "");
        p
    }
}

use crate::provider_k::plan_semantics_lookup;
pub(crate) fn pages(plan: &Plan, r: &exact_plan::RoutesRow) -> Option<Vec<String>> {
    let name = plan.str(r.pages).as_bytes();
    let data = plan.bytes(r.pages_args);
    // Each list item requires at least its type tag and four length bytes.
    let mut spans = vec![0; data.len() / 5];
    let mut storage = vec![0; data.len()];
    let n =
        plan_semantics_lookup(b"", b"", name, data, 9, 0, 0, 0, &mut spans, &mut storage).unwrap();
    if n == u32::MAX {
        return None;
    }
    Some(
        spans[..n as usize]
            .iter()
            .map(|&word| {
                let start = word as u32 as usize;
                let size = (word >> 32) as usize;
                String::from_utf8(storage[start..start + size].to_vec()).unwrap()
            })
            .collect(),
    )
}
pub(crate) fn resources(plan: &Plan, g: &exact_plan::RouteGuardsRow) -> Vec<u32> {
    let name = plan.str(g.resources).as_bytes();
    let mut ids = vec![0; name.len() / 2 + 1];
    let n = plan_semantics_lookup(b"", b"", name, b"", 8, 0, 0, 0, &mut ids, &mut []).unwrap();
    ids[..n as usize]
        .iter()
        .map(|&id| u32::try_from(id).unwrap())
        .collect()
}
