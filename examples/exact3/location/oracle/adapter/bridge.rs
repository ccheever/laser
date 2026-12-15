// Representation conversions at the generated ABI boundary.
use crate::*;
use std::collections::BTreeMap;
include!("fixes.rs");

pub fn text(v: &mut Vec<u8>, s: &str) {
    v.extend((s.len() as u64).to_le_bytes());
    v.extend(s.as_bytes());
}
fn map(v: &mut Vec<u8>, m: &BTreeMap<String, String>) {
    v.extend((m.len() as u64).to_le_bytes());
    for (k, b) in m {
        text(v, k);
        text(v, b);
    }
}
pub fn wire(w: &Wire) -> Vec<u8> {
    let mut v = vec![];
    text(&mut v, &w.path);
    map(&mut v, &w.query);
    v.push(w.context.is_some() as u8);
    if let Some(s) = &w.context {
        text(&mut v, s);
    }
    map(&mut v, &w.outlets);
    v
}
pub fn dest(d: &Destination) -> Vec<u8> {
    let mut v = vec![];
    text(&mut v, &d.route);
    v.extend((d.params.len() as u64).to_le_bytes());
    for (k, b) in &d.params {
        text(&mut v, k);
        match b {
            Parameter::Text(s) => {
                v.push(0);
                text(&mut v, s)
            }
            Parameter::Enum(s) => {
                v.push(5);
                text(&mut v, s)
            }
            Parameter::Uint(n) => {
                v.push(1);
                v.extend(n.to_le_bytes())
            }
            Parameter::Bool(b) => v.extend([2, *b as u8]),
            Parameter::SafeUint(n) => {
                v.push(3);
                v.extend(n.to_le_bytes())
            }
            Parameter::SafeInt(n) => {
                v.push(4);
                v.extend(n.to_le_bytes())
            }
        }
    }
    v
}
pub fn tree(x: &Location) -> Vec<u8> {
    let mut v = dest(&x.destination);
    v.push(x.context.is_some() as u8);
    if let Some(d) = &x.context {
        v.extend(dest(d));
    }
    v.extend((x.outlets.len() as u64).to_le_bytes());
    for (k, x) in &x.outlets {
        text(&mut v, k);
        v.extend(tree(x));
    }
    v.push(x.fragment.is_some() as u8);
    if let Some(f) = &x.fragment {
        text(&mut v, f);
    }
    v
}
pub struct Reply(pub Vec<u32>, pub usize);
impl Reply {
    fn get(&self, p: usize, i: usize) -> usize {
        if p == 0 {
            0
        } else {
            self.0[p + i] as usize
        }
    }
    pub fn bytes(&self, p: usize) -> Vec<u8> {
        self.0[p + 1..p + 1 + self.get(p, 0)]
            .iter()
            .map(|&n| n as u8)
            .collect()
    }
    pub fn text(&self, p: usize) -> String {
        String::from_utf8(self.bytes(p)).unwrap()
    }
    pub fn string(&self) -> String {
        self.text(self.1)
    }
    fn list(&self, p: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(Some(self.get(p, 0)), move |&e| Some(self.get(e, 0)))
            .take_while(|&n| n != 0)
    }
    fn strings(&self, p: usize) -> BTreeMap<String, String> {
        self.list(p)
            .map(|e| (self.text(self.get(e, 1)), self.text(self.get(e, 2))))
            .collect()
    }
    pub fn wire(&self, p: usize) -> Wire {
        let c = self.get(p, 2);
        Wire {
            path: self.text(self.get(p, 0)),
            query: self.strings(self.get(p, 1)),
            context: (c != 0).then(|| self.text(c)),
            outlets: self.strings(self.get(p, 3)),
        }
    }
    pub fn dest(&self, p: usize) -> Destination {
        let params = self
            .list(self.get(p, 1))
            .map(|e| {
                let s = self.text(self.get(e, 2));
                let value = match self.get(e, 3) {
                    0 => Parameter::Text(s),
                    1 => Parameter::Uint(s.parse().unwrap()),
                    2 => Parameter::Bool(s.parse().unwrap()),
                    3 => Parameter::SafeUint(s.parse().unwrap()),
                    4 => Parameter::SafeInt(s.parse().unwrap()),
                    5 => Parameter::Enum(s),
                    _ => unreachable!(),
                };
                (self.text(self.get(e, 1)), value)
            })
            .collect();
        Destination {
            route: self.text(self.get(self.get(p, 0), 0)),
            params,
        }
    }
    fn node(&self, p: usize) -> Location {
        let c = self.get(p, 2);
        let f = self.get(p, 4);
        Location {
            destination: self.dest(p),
            context: (c != 0).then(|| self.dest(c)),
            fragment: (f != 0).then(|| self.text(f)),
            outlets: self
                .list(self.get(p, 3))
                .map(|e| (self.text(self.get(e, 1)), self.node(self.get(e, 2))))
                .collect(),
        }
    }
    pub fn tree(&self, p: usize) -> Location {
        self.node(self.get(p, 1))
    }
    pub fn chain(&self) -> Vec<Destination> {
        self.list(self.1)
            .map(|e| self.dest(self.get(e, 1)))
            .collect()
    }
    fn panes(&self, mut p: usize) -> Vec<Pane> {
        let mut panes = vec![];
        while p != 0 {
            let mut address = vec![];
            let mut x = self.get(p, 1);
            while self.get(x, 5) != 0 {
                address.push(self.text(self.get(x, 6)));
                x = self.get(x, 5);
            }
            address.reverse();
            let mut stack = vec![];
            let mut e = self.get(p, 2);
            while e != 0 {
                stack.push(self.dest(self.get(e, 1)));
                e = self.get(e, 0);
            }
            stack.reverse();
            panes.push(Pane { address, stack });
            p = self.get(p, 0);
        }
        panes.reverse();
        panes
    }
    pub fn projection(&self) -> Projection {
        Projection {
            columns: self.panes(self.get(self.1, 0)),
            modals: self.panes(self.get(self.1, 1)),
        }
    }
}
pub fn run(op: u32, raw: &[u8], replies: &[u8], cfg: &str) -> Result<Reply, Refusal> {
    // The generated ABI carries u32 lengths. Bound the first allocation
    // and stop on an unrepresentable request or a failed reservation.
    let limit = || Refusal {
        reason: Reason::Limit,
        detail: "adapter workspace".into(),
        fix: "reduce the request to fit the available K workspace",
    };
    let bytes = raw
        .len()
        .checked_add(replies.len())
        .and_then(|n| n.checked_add(cfg.len()))
        .filter(|&n| n <= u32::MAX as usize - 64)
        .ok_or_else(limit)?;
    let mut n = 2048 + 32 * bytes.min(32768);
    loop {
        let mut mem = Vec::new();
        mem.try_reserve_exact(n).map_err(|_| limit())?;
        mem.resize(n, 0);
        let h = loc_k::loc_call(&mut mem, op, raw, replies, cfg.as_bytes()).unwrap();
        if mem[1] != 0 {
            if n == u32::MAX as usize {
                return Err(limit());
            }
            n = n.saturating_mul(2).min(u32::MAX as usize);
            continue;
        }
        let r = Reply(mem, h as usize);
        if r.0[2] != 0 {
            use Reason::*;
            let reason = [
                Table,
                Syntax,
                Escape,
                Utf8,
                UnknownRoute,
                UnknownParameter,
                Duplicate,
                Missing,
                Type,
                Placement,
                Limit,
            ][r.0[2] as usize - 1];
            return Err(Refusal {
                reason,
                detail: r.text(r.0[3] as usize),
                fix: fix(&r.text(r.0[4] as usize)),
            });
        }
        return Ok(r);
    }
}
pub fn call(op: u32, b: &[u8], cfg: &str) -> Result<Reply, Refusal> {
    run(op, b, &[], cfg)
}
pub fn invoke<S: Spelling + ?Sized>(
    codec: &S,
    table: &Routes,
    op: u32,
    b: &[u8],
) -> Result<Reply, Refusal> {
    let mut replies = vec![];
    loop {
        let r = run(op, b, &replies, table.config())?;
        let arg = r.0[28] as usize;
        match r.0[27] {
            0 => return Ok(r),
            1 => replies.extend(wire(&codec.read(table, &r.text(arg))?)),
            2 => text(&mut replies, &codec.write(table, r.wire(arg))?),
            _ => unreachable!(),
        }
    }
}
pub fn esc(s: &str) -> String {
    call(73, s.as_bytes(), "").unwrap().string()
}
pub fn field(s: &str) -> String {
    format!("~{}", esc(s))
}
pub fn fields(xs: &[&str]) -> String {
    strings(xs.iter().map(|s| field(s)))
}
pub fn sorted(values: Vec<String>) -> Vec<String> {
    let mut data = (values.len() as u64).to_le_bytes().to_vec();
    for value in values {
        text(&mut data, &value);
    }
    let r = call(84, &data, "").unwrap();
    r.list(r.1).map(|e| r.text(r.get(e, 1))).collect()
}
fn strings(i: impl Iterator<Item = String>) -> String {
    i.collect::<Vec<_>>().join(",")
}
pub fn def(name: &str, kind: Kind, required: bool) -> String {
    let (tag, values) = match kind {
        Kind::Text => (0, String::new()),
        Kind::Uint => (1, String::new()),
        Kind::Bool => (2, String::new()),
        Kind::SafeUint => (3, String::new()),
        Kind::SafeInt => (4, String::new()),
        Kind::Enum(v) => (5, v.iter().map(|s| esc(s)).collect::<Vec<_>>().join("+")),
    };
    format!("{}:{tag}:{}:{values}", esc(name), required as u8)
}
pub fn defs(params: &[Param]) -> String {
    strings(params.iter().map(|d| def(d.name, d.kind, d.required)))
}
pub fn pages(p: Option<&StaticPages>) -> String {
    p.map(|a| format!("+{}", strings(a.0.iter().map(|s| esc(s)))))
        .unwrap_or_default()
}
pub fn config(rows: &[Route], domains: &BTreeMap<&str, StaticPages>) -> String {
    rows.iter()
        .map(|r| {
            let places = strings(r.places.iter().map(|p| {
                match p {
                    Place::Main => "M",
                    Place::Context => "C",
                    Place::Outlet(k) => k,
                }
                .to_string()
            }));
            format!(
                "{}|{}|{}|{places}|{}|{}|{}|{}|{}|{}",
                field(r.name),
                field(r.pattern),
                defs(r.params),
                fields(r.contexts),
                r.default_context.map(field).unwrap_or_default(),
                fields(r.outlets),
                r.parent.map(field).unwrap_or_default(),
                r.presentation as u32,
                pages(domains.get(r.name))
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
pub fn redirects(rules: &[Redirect]) -> String {
    rules
        .iter()
        .map(|r| {
            format!(
                "\n>|{}|{}|{}|{}",
                field(r.from_pattern),
                field(r.to_route),
                strings(
                    r.param_map
                        .iter()
                        .map(|(d, s)| format!("{}:{}", field(d), field(s)))
                ),
                r.status
            )
        })
        .collect()
}
pub fn declared(
    rows: &[Declared],
    params: &[&str],
    queries: &[&str],
    typed: &[DeclaredParam],
    rules: &[Redirect],
    policies: &[WindowPolicy],
) -> String {
    let mut cfg = format!("!|{}|{}", fields(params), fields(queries));
    for (i, r) in rows.iter().enumerate() {
        let parent = r.parent.map(|v| v.to_string()).unwrap_or_default();
        let flag = if r.notfound {
            "N"
        } else if r.tab {
            "T"
        } else {
            "D"
        };
        let defs = strings(typed.iter().filter(|x| x.route_index == i).map(|x| {
            format!(
                "{}:{}{}",
                def(x.name, x.kind, x.required),
                x.identity as u8,
                x.default_value
                    .map(|s| format!(":{}", esc(s)))
                    .unwrap_or_default()
            )
        }));
        let policy = policies.get(i).map(|p| *p as u32).unwrap_or_default();
        cfg.push_str(&format!(
            "\n{}|{}|{defs}|||||{parent}||{}|{flag}|{policy}",
            field(r.name),
            field(r.pattern),
            pages(r.pages.as_ref())
        ));
    }
    cfg + &redirects(rules)
}
