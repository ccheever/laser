// Generated comparison of model.rs with K. oracle/rust.py makes this file
// part of a binary whose crate root is the unmodified location source
// built with debug assertions, so Routes::observed and path_visits exist.
// Every case calls the Rust function and the K operation on the same
// generated input and compares the whole answer: the value, or the
// reason, detail and fix of a refusal, or serde's message.

use std::collections::BTreeMap;

#[allow(dead_code, unused_imports)]
mod frames {
    include!(concat!(env!("LOC_ORACLE"), "/frames.rs"));
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % (n as u64)) as usize
    }
    fn chance(&mut self, num: usize, den: usize) -> bool {
        self.below(den) < num
    }
    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }
}

// ---- K replies -------------------------------------------------------

fn get(mem: &[u32], p: usize, i: usize) -> usize {
    if p == 0 {
        0
    } else {
        mem[p + i] as usize
    }
}

fn k_bytes(mem: &[u32], p: usize) -> Vec<u8> {
    if p == 0 {
        return Vec::new();
    }
    let len = mem[p] as usize;
    mem[p + 1..p + 1 + len].iter().map(|&n| n as u8).collect()
}

fn k_text(mem: &[u32], p: usize) -> String {
    String::from_utf8_lossy(&k_bytes(mem, p)).into_owned()
}

fn k_list(mem: &[u32], p: usize) -> Vec<usize> {
    let mut out = vec![];
    let mut e = get(mem, p, 0);
    while e != 0 {
        out.push(e);
        e = get(mem, e, 0);
    }
    out
}

const REASONS: [Reason; 11] = [
    Reason::Table,
    Reason::Syntax,
    Reason::Escape,
    Reason::Utf8,
    Reason::UnknownRoute,
    Reason::UnknownParameter,
    Reason::Duplicate,
    Reason::Missing,
    Reason::Type,
    Reason::Placement,
    Reason::Limit,
];

#[derive(Debug, PartialEq, Eq)]
enum Out {
    Ok(String),
    Err(String, String, String),
}

fn rust_out<T>(r: Result<T, Refusal>, show: impl FnOnce(T) -> String) -> Out {
    match r {
        Ok(v) => Out::Ok(show(v)),
        Err(e) => Out::Err(format!("{:?}", e.reason), e.detail, e.fix.to_string()),
    }
}

fn k_out(mem: &[u32], h: usize, show: impl FnOnce(&[u32], usize) -> String) -> Out {
    if mem[2] != 0 {
        let code = mem[2] as usize;
        let reason = REASONS
            .get(code.wrapping_sub(1))
            .map_or(format!("code {code}"), |r| format!("{r:?}"));
        return Out::Err(reason, k_text(mem, mem[3] as usize), k_text(mem, mem[4] as usize));
    }
    if h == 0 {
        return Out::Ok("<no value>".into());
    }
    Out::Ok(show(mem, h))
}

fn call(mem: &mut Vec<u32>, op: u32, raw: &[u8], replies: &[u8], cfg: &str) -> usize {
    loop {
        let h = k::loc_call(mem, op, raw, replies, cfg.as_bytes()).unwrap() as usize;
        if mem[1] != 0 {
            let next = mem.len().saturating_mul(2);
            mem.resize(next, 0);
            continue;
        }
        return h;
    }
}

fn run(mem: &mut Vec<u32>, op: u32, raw: &[u8], key: &[u8], cfg: &str) -> usize {
    loop {
        let h = k::loc_run(mem, op, raw, key, cfg.as_bytes()).unwrap() as usize;
        if mem[1] != 0 {
            let next = mem.len().saturating_mul(2);
            mem.resize(next, 0);
            continue;
        }
        return h;
    }
}

// ---- One textual form for destinations and trees on both sides --------

fn tag_of(v: &Parameter) -> (u32, String) {
    match v {
        Parameter::Text(s) => (0, s.clone()),
        Parameter::Uint(n) => (1, n.to_string()),
        Parameter::Bool(b) => (2, b.to_string()),
        Parameter::SafeUint(n) => (3, n.to_string()),
        Parameter::SafeInt(n) => (4, n.to_string()),
        Parameter::Enum(s) => (5, s.clone()),
    }
}

fn show_dest(route: &str, params: &BTreeMap<String, (u32, String)>) -> String {
    format!("{route:?}{params:?}")
}

fn rust_dest(d: &Destination) -> String {
    show_dest(d.route(), &d.params().iter().map(|(k, v)| (k.clone(), tag_of(v))).collect())
}

fn rust_tree(x: &Location) -> String {
    format!(
        "L({};{};{{{}}};{:?})",
        rust_dest(x.destination()),
        x.context().map(rust_dest).unwrap_or_default(),
        x.outlets()
            .iter()
            .map(|(k, v)| format!("{k:?}:{}", rust_tree(v)))
            .collect::<Vec<_>>()
            .join(","),
        x.fragment()
    )
}

fn k_dest(mem: &[u32], p: usize) -> String {
    let route = k_text(mem, get(mem, get(mem, p, 0), 0));
    let mut params = BTreeMap::new();
    for e in k_list(mem, get(mem, p, 1)) {
        params.insert(
            k_text(mem, get(mem, e, 1)),
            (get(mem, e, 3) as u32, k_text(mem, get(mem, e, 2))),
        );
    }
    show_dest(&route, &params)
}

fn k_node(mem: &[u32], p: usize) -> String {
    let c = get(mem, p, 2);
    let f = get(mem, p, 4);
    format!(
        "L({};{};{{{}}};{:?})",
        k_dest(mem, p),
        if c == 0 { String::new() } else { k_dest(mem, c) },
        k_list(mem, get(mem, p, 3))
            .into_iter()
            .map(|e| format!("{:?}:{}", k_text(mem, get(mem, e, 1)), k_node(mem, get(mem, e, 2))))
            .collect::<Vec<_>>()
            .join(","),
        (f != 0).then(|| k_text(mem, f))
    )
}

// ---- Requests in the adapter's representation --------------------------

fn put_text(v: &mut Vec<u8>, s: &str) {
    v.extend((s.len() as u64).to_le_bytes());
    v.extend(s.as_bytes());
}

fn put_dest(v: &mut Vec<u8>, route: &str, params: &BTreeMap<String, Parameter>) {
    put_text(v, route);
    v.extend((params.len() as u64).to_le_bytes());
    for (k, b) in params {
        put_text(v, k);
        match b {
            Parameter::Text(s) => {
                v.push(0);
                put_text(v, s)
            }
            Parameter::Enum(s) => {
                v.push(5);
                put_text(v, s)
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
}

fn put_tree(v: &mut Vec<u8>, x: &Location) {
    put_dest(v, x.destination().route(), x.destination().params());
    v.push(x.context().is_some() as u8);
    if let Some(d) = x.context() {
        put_dest(v, d.route(), d.params());
    }
    v.extend((x.outlets().len() as u64).to_le_bytes());
    for (k, c) in x.outlets() {
        put_text(v, k);
        put_tree(v, c);
    }
    v.push(x.fragment().is_some() as u8);
    if let Some(f) = x.fragment() {
        put_text(v, f);
    }
}

fn tree_bytes(route: &str, params: &BTreeMap<String, Parameter>, context: Option<&Destination>, outlets: &BTreeMap<String, Location>) -> Vec<u8> {
    let mut v = vec![];
    put_dest(&mut v, route, params);
    v.push(context.is_some() as u8);
    if let Some(d) = context {
        put_dest(&mut v, d.route(), d.params());
    }
    v.extend((outlets.len() as u64).to_le_bytes());
    for (k, c) in outlets {
        put_text(&mut v, k);
        put_tree(&mut v, c);
    }
    v.push(0);
    v
}

// ---- Generated tables ----------------------------------------------------

const NAMES: &[&str] = &["home", "inbox", "detail", "page", "item", "a", "b", "c-d", "_x", "Note", "x_1"];
const BAD_NAMES: &[&str] = &["", "1a", "x-1", "a b", "a|b", "é", "M", "C", "a,b", "~a", "%41", "a-", "-a", "a\nb", "a:b", "a+b"];
const LITERALS: &[&str] = &["a", "b", "inbox", "x-1", "2", "item-3", "007", "true", "-1"];
const BAD_LITERALS: &[&str] = &["", "A", "a.b", "a b", "é", "%20", "a,b", "a|b", "a_b"];
const CAPTURES: &[&str] = &["id", "q", "n", "flag", "e", "_s", "$d", "x"];
const BAD_CAPTURES: &[&str] = &["1x", "", "a-b", "é", ":", "a b"];
const EXTRA_PARAMS: &[&str] = &["extra", "_hidden", "id", "q", "", "a b", "z"];
const VARIANTS: &[&[&str]] = &[
    &["a"], &["a", "b"], &["b", "c"], &["1", "2"], &["true", "false"], &["0", "-1"],
    &["a", "b", "c"], &["inbox", "2"], &["x y", "a/b"], &[], &["a", "a"], &["", "a"],
];
const OUTLETS: &[&str] = &["side", "main", "s-2", "9"];
const BAD_OUTLETS: &[&str] = &["M", "C", "Side", "", "a,b", "s|t", "~s", "%73"];
const PAGES: &[&str] = &["a", "b", "x y", "inbox", "1", "2", "true", "", "a/b", "é", ".", "-1"];

#[derive(Clone)]
struct Spec {
    name: &'static str,
    pattern: String,
    params: Vec<Param<'static>>,
    places: Vec<Place<'static>>,
    contexts: Vec<&'static str>,
    default_context: Option<&'static str>,
    outlets: Vec<&'static str>,
    parent: Option<&'static str>,
    presentation: Presentation,
}

struct Table {
    specs: Vec<Spec>,
    pages: Vec<(&'static str, Vec<&'static str>)>,
    // A row placed in its own outlets, for nesting past the limits.
    nest: Option<usize>,
}

fn kind(rng: &mut Rng) -> Kind<'static> {
    match rng.below(10) {
        0..=3 => Kind::Text,
        4 => Kind::Uint,
        5 => Kind::SafeUint,
        6 => Kind::SafeInt,
        7 => Kind::Bool,
        _ => {
            let n = if rng.chance(1, 6) { VARIANTS.len() } else { VARIANTS.len() - 3 };
            Kind::Enum(VARIANTS[rng.below(n)])
        }
    }
}

// `clean` draws only well-formed tokens, so the deeper checks (contexts,
// parents, overlaps, static paths) are reached as often as the first ones.
fn gen_table(rng: &mut Rng, clean: bool) -> Table {
    let bad = |rng: &mut Rng, den: usize| !clean && rng.chance(1, den);
    let n = 1 + rng.below(6);
    let mut names: Vec<&'static str> = vec![];
    for _ in 0..n {
        let name = if bad(rng, 10) {
            rng.pick(BAD_NAMES)
        } else if !names.is_empty() && rng.chance(1, 25) {
            rng.pick(&names)
        } else {
            rng.pick(NAMES)
        };
        names.push(name);
    }
    let mut specs = vec![];
    for &name in &names {
        let mut params: Vec<Param<'static>> = vec![];
        let pattern = if bad(rng, 25) {
            rng.pick(&["", "a", "a/b", ":id", "é/"]).to_string()
        } else if rng.chance(1, 8) {
            "/".to_string()
        } else {
            let segs = 1 + rng.below(4);
            let mut p = String::new();
            for _ in 0..segs {
                p.push('/');
                if rng.chance(2, 5) {
                    let cap = if bad(rng, 12) { rng.pick(BAD_CAPTURES) } else { rng.pick(CAPTURES) };
                    p.push(':');
                    p.push_str(cap);
                    if !cap.is_empty() && !params.iter().any(|q| q.name == cap) || rng.chance(1, 30) {
                        params.push(Param { name: cap, kind: kind(rng), required: !rng.chance(1, 14) });
                    }
                } else {
                    p.push_str(if bad(rng, 12) { rng.pick(BAD_LITERALS) } else { rng.pick(LITERALS) });
                }
            }
            if bad(rng, 30) {
                p.push('/');
            }
            p
        };
        for _ in 0..rng.below(3) {
            let name = rng.pick(EXTRA_PARAMS);
            if clean && (name.is_empty() || name.starts_with('_') || name.contains(' ') || params.iter().any(|q| q.name == name)) {
                continue;
            }
            params.push(Param { name, kind: kind(rng), required: rng.chance(1, 4) });
        }
        let mut places = vec![];
        let count = if bad(rng, 30) { 0 } else { 1 + rng.below(3) };
        for _ in 0..count {
            let place = match rng.below(10) {
                0..=4 => Place::Main,
                5..=7 => Place::Context,
                _ => Place::Outlet(if bad(rng, 4) { rng.pick(BAD_OUTLETS) } else { rng.pick(OUTLETS) }),
            };
            if clean && places.contains(&place) {
                continue;
            }
            places.push(place);
        }
        let mut contexts = vec![];
        for _ in 0..rng.below(3) {
            contexts.push(if rng.chance(1, 15) { rng.pick(NAMES) } else { rng.pick(&names) });
        }
        let default_context = if rng.chance(3, 10) {
            Some(if !contexts.is_empty() && !rng.chance(1, 8) { rng.pick(&contexts) } else { rng.pick(&names) })
        } else {
            None
        };
        let mut outlets = vec![];
        for _ in 0..rng.below(3) {
            let o = if bad(rng, 6) { rng.pick(BAD_OUTLETS) } else { rng.pick(OUTLETS) };
            if clean && outlets.contains(&o) {
                continue;
            }
            outlets.push(o);
        }
        let parent = if rng.chance(1, 4) {
            Some(if rng.chance(1, 12) { rng.pick(NAMES) } else { rng.pick(&names) })
        } else {
            None
        };
        let presentation = rng.pick(&[Presentation::Column, Presentation::Modal, Presentation::ModalOnPhone]);
        specs.push(Spec { name, pattern, params, places, contexts, default_context, outlets, parent, presentation });
    }
    let mut pages = vec![];
    if rng.chance(1, 3) {
        for _ in 0..1 + rng.below(2) {
            let name = if rng.chance(1, 10) { rng.pick(NAMES) } else { rng.pick(&names) };
            let mut values = vec![];
            for _ in 0..rng.below(4) {
                values.push(rng.pick(PAGES));
            }
            pages.push((name, values));
        }
    }
    Table { specs, pages, nest: None }
}

fn first<'t>(t: &'t Table, name: &str) -> Option<&'t Spec> {
    t.specs.iter().find(|s| s.name == name)
}

// Bend a clean table toward acceptance, so that the checks after the first
// refusal are reached: contexts name rows that may be contexts, a default
// context is one of them and needs no parameters, a parent comes earlier,
// may be Main and has its required parameters repeated, and with `nest`
// one row may hold itself in up to three outlets.
fn repair(rng: &mut Rng, t: &mut Table, nest: bool) {
    for i in 0..t.specs.len() {
        let snapshot = Table { specs: t.specs.clone(), pages: t.pages.clone(), nest: None };
        let can_context = |n: &str| first(&snapshot, n).is_some_and(|s| s.places.contains(&Place::Context));
        let no_required = |n: &str| first(&snapshot, n).is_some_and(|s| s.params.iter().all(|p| !p.required));
        let mut spec = t.specs[i].clone();
        spec.contexts.retain(|c| can_context(c));
        spec.contexts.dedup();
        if spec.default_context.is_some_and(|d| !spec.contexts.contains(&d) || !no_required(d)) {
            spec.default_context = None;
        }
        if spec.default_context.is_none() && rng.chance(1, 3) {
            if let Some(&d) = spec.contexts.iter().find(|c| no_required(c)) {
                spec.default_context = Some(d);
            }
        }
        let earlier: Vec<&'static str> = snapshot.specs[..i].iter().filter(|s| s.places.contains(&Place::Main)).map(|s| s.name).collect();
        spec.parent = if earlier.is_empty() || rng.chance(1, 3) { None } else { Some(rng.pick(&earlier)) };
        let mut ancestor = spec.parent;
        for _ in 0..8 {
            let Some(name) = ancestor else { break };
            let Some(a) = first(&snapshot, name) else { break };
            for p in a.params.iter().filter(|p| p.required) {
                match spec.params.iter_mut().find(|q| q.name == p.name) {
                    Some(q) => *q = *p,
                    None => spec.params.push(*p),
                }
            }
            ancestor = a.parent;
        }
        t.specs[i] = spec;
    }
    if nest {
        let r = rng.below(t.specs.len());
        let spec = &mut t.specs[r];
        if !spec.places.contains(&Place::Main) {
            spec.places.push(Place::Main);
        }
        for _ in 0..1 + rng.below(3) {
            let o = rng.pick(OUTLETS);
            if !spec.places.contains(&Place::Outlet(o)) {
                spec.places.push(Place::Outlet(o));
            }
            if !spec.outlets.contains(&o) {
                spec.outlets.push(o);
            }
        }
        t.nest = Some(r);
    }
}

fn rows_of(t: &Table) -> Vec<Route<'_>> {
    t.specs
        .iter()
        .map(|s| Route {
            name: s.name,
            pattern: &s.pattern,
            params: &s.params,
            places: &s.places,
            contexts: &s.contexts,
            default_context: s.default_context,
            outlets: &s.outlets,
            parent: s.parent,
            presentation: s.presentation,
        })
        .collect()
}

fn page_map(t: &Table, with_pages: bool) -> BTreeMap<&'static str, Vec<&'static str>> {
    if with_pages { t.pages.iter().cloned().collect() } else { BTreeMap::new() }
}

fn static_pages(t: &Table, with_pages: bool) -> Vec<(&'static str, StaticPages)> {
    if !with_pages {
        return vec![];
    }
    t.pages
        .iter()
        .map(|(n, xs)| (*n, StaticPages::new(xs.iter().map(|s| s.to_string()).collect())))
        .collect()
}

// The adapter's table frame (oracle/adapter/bridge.rs config), with the
// page domains as the caller gave them rather than as StaticPages sorted them.
fn table_cfg(t: &Table, with_pages: bool) -> String {
    let pages = page_map(t, with_pages);
    let lines: Vec<String> = t
        .specs
        .iter()
        .map(|r| {
            let places = r
                .places
                .iter()
                .map(|p| match p {
                    Place::Main => "M".to_string(),
                    Place::Context => "C".to_string(),
                    Place::Outlet(k) => frames::field(k),
                })
                .collect::<Vec<_>>()
                .join(",");
            let defs = r.params.iter().map(|d| frames::def(d.name, d.kind, d.required)).collect::<Vec<_>>().join(",");
            format!(
                "{}|{}|{defs}|{places}|{}|{}|{}|{}|{}|{}",
                frames::field(r.name),
                frames::field(&r.pattern),
                frames::fields(&r.contexts),
                r.default_context.map(frames::field).unwrap_or_default(),
                frames::fields(&r.outlets),
                r.parent.map(frames::field).unwrap_or_default(),
                r.presentation as u32,
                pages.get(r.name).map(|xs| format!("+{}", frames::fields(xs))).unwrap_or_default()
            )
        })
        .collect();
    let mut lines = lines;
    if !pages.is_empty() {
        lines.push("*".into());
    }
    lines.join("\n")
}

fn patterns_cfg(t: &Table) -> String {
    t.specs
        .iter()
        .map(|r| {
            let defs = r.params.iter().map(|d| frames::def(d.name, d.kind, d.required)).collect::<Vec<_>>().join(",");
            format!("{}|{}|{defs}", frames::field(r.name), frames::field(&r.pattern))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// ---- Generated values ------------------------------------------------------

const TEXTS: &[&str] = &["", ".", "..", "a", "b", "a/b", "a\\b", "x y", "é", "inbox", "1", "2", "true", "%2F", "-0", "-1", "007"];
const ENUMS: &[&str] = &["a", "b", "c", "", "1", "2", "true", "false", "x y", "0", "-1", "inbox", "z"];
const SAFE: u64 = (1 << 53) - 1;

fn uint(rng: &mut Rng) -> u64 {
    match rng.below(8) {
        0 => 0,
        1 => 1 + rng.below(9) as u64,
        2 => SAFE,
        3 => SAFE + 1,
        4 => u64::MAX,
        5 => rng.next() >> rng.below(64),
        _ => rng.below(100) as u64,
    }
}

fn int(rng: &mut Rng) -> i64 {
    match rng.below(10) {
        0 => 0,
        1 => -1,
        2 => SAFE as i64,
        3 => -(SAFE as i64),
        4 => SAFE as i64 + 1,
        5 => -(SAFE as i64) - 1,
        6 => i64::MIN,
        7 => i64::MAX,
        8 => (rng.next() as i64) >> rng.below(64),
        _ => rng.below(200) as i64 - 100,
    }
}

fn value(rng: &mut Rng, want: Option<Kind<'static>>, pages: Option<&Vec<&'static str>>) -> Parameter {
    let k = match want {
        Some(k) if !rng.chance(1, 5) => k,
        _ => kind(rng),
    };
    if let Some(xs) = pages {
        if !xs.is_empty() && rng.chance(2, 3) {
            let s = rng.pick(xs);
            return match k {
                Kind::Uint => s.parse().map(Parameter::Uint).unwrap_or(Parameter::Text(s.into())),
                Kind::SafeUint => s.parse().map(Parameter::SafeUint).unwrap_or(Parameter::Text(s.into())),
                Kind::SafeInt => s.parse().map(Parameter::SafeInt).unwrap_or(Parameter::Text(s.into())),
                Kind::Bool => s.parse().map(Parameter::Bool).unwrap_or(Parameter::Text(s.into())),
                Kind::Enum(_) => Parameter::Enum(s.into()),
                Kind::Text => Parameter::Text(s.into()),
            };
        }
    }
    match k {
        Kind::Text => Parameter::Text(rng.pick(TEXTS).into()),
        Kind::Uint => Parameter::Uint(uint(rng)),
        Kind::SafeUint => Parameter::SafeUint(uint(rng)),
        Kind::SafeInt => Parameter::SafeInt(int(rng)),
        Kind::Bool => Parameter::Bool(rng.chance(1, 2)),
        Kind::Enum(vs) => Parameter::Enum(if !vs.is_empty() && rng.chance(4, 5) { rng.pick(vs) } else { rng.pick(ENUMS) }.into()),
    }
}

fn gen_params(rng: &mut Rng, t: &Table, route: &str) -> BTreeMap<String, Parameter> {
    let mut params = BTreeMap::new();
    let pages = t.pages.iter().rev().find(|(n, _)| *n == route).map(|(_, xs)| xs);
    if let Some(spec) = t.specs.iter().find(|s| s.name == route) {
        for p in &spec.params {
            if rng.chance(if p.required { 9 } else { 4 }, 10) {
                let captured = spec.pattern.split('/').any(|s| s.strip_prefix(':') == Some(p.name));
                params.insert(p.name.to_string(), value(rng, Some(p.kind), if captured { pages } else { None }));
            }
        }
    }
    if rng.chance(1, 8) {
        params.insert(rng.pick(EXTRA_PARAMS).to_string(), value(rng, None, None));
    }
    params
}

fn gen_route(rng: &mut Rng, t: &Table) -> &'static str {
    if rng.chance(1, 12) { rng.pick(NAMES) } else { t.specs[rng.below(t.specs.len())].name }
}

// A URL from the grammar of the table, for lookups on an observed table.
fn gen_url(rng: &mut Rng, t: &Table) -> String {
    let spec = &t.specs[rng.below(t.specs.len())];
    let pages = t.pages.iter().rev().find(|(n, _)| *n == spec.name).map(|(_, xs)| xs);
    let mut url = String::new();
    for seg in spec.pattern.split('/').skip(1) {
        url.push('/');
        match seg.strip_prefix(':') {
            Some(name) => {
                let k = spec.params.iter().find(|p| p.name == name).map(|p| p.kind);
                let v = value(rng, k, pages);
                url.push_str(&frames::esc(&tag_of(&v).1));
            }
            None => url.push_str(seg),
        }
    }
    if url.is_empty() || rng.chance(1, 20) {
        url = rng.pick(&["/", "/a", "/zz/top", "/inbox/2", "/a/b/c/d/e"]).to_string();
    }
    if rng.chance(1, 5) {
        url.push_str(rng.pick(&["?q=1", "?id=a&id=b", "?x", "?_context=home", "?flag=true"]));
    }
    url
}

// ---- serde for Reason, driven without a format crate ------------------------

#[derive(Debug)]
struct SerdeError(String);
impl std::fmt::Display for SerdeError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for SerdeError {}
impl serde::ser::Error for SerdeError {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        SerdeError(msg.to_string())
    }
}
impl serde::de::Error for SerdeError {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        SerdeError(msg.to_string())
    }
}

// Records serialize_unit_variant and refuses every other shape.
struct Capture;
macro_rules! refuse_ser {
    ($($name:ident($($arg:ty),*) -> $ret:ty;)*) => {
        $(fn $name(self, $(_: $arg),*) -> Result<$ret, SerdeError> { Err(SerdeError(stringify!($name).into())) })*
    };
}
impl serde::Serializer for Capture {
    type Ok = (String, u32, String);
    type Error = SerdeError;
    type SerializeSeq = serde::ser::Impossible<Self::Ok, SerdeError>;
    type SerializeTuple = serde::ser::Impossible<Self::Ok, SerdeError>;
    type SerializeTupleStruct = serde::ser::Impossible<Self::Ok, SerdeError>;
    type SerializeTupleVariant = serde::ser::Impossible<Self::Ok, SerdeError>;
    type SerializeMap = serde::ser::Impossible<Self::Ok, SerdeError>;
    type SerializeStruct = serde::ser::Impossible<Self::Ok, SerdeError>;
    type SerializeStructVariant = serde::ser::Impossible<Self::Ok, SerdeError>;
    fn serialize_unit_variant(self, name: &'static str, index: u32, variant: &'static str) -> Result<Self::Ok, SerdeError> {
        Ok((name.into(), index, variant.into()))
    }
    refuse_ser! {
        serialize_bool(bool) -> Self::Ok;
        serialize_i8(i8) -> Self::Ok;
        serialize_i16(i16) -> Self::Ok;
        serialize_i32(i32) -> Self::Ok;
        serialize_i64(i64) -> Self::Ok;
        serialize_u8(u8) -> Self::Ok;
        serialize_u16(u16) -> Self::Ok;
        serialize_u32(u32) -> Self::Ok;
        serialize_u64(u64) -> Self::Ok;
        serialize_f32(f32) -> Self::Ok;
        serialize_f64(f64) -> Self::Ok;
        serialize_char(char) -> Self::Ok;
        serialize_str(&str) -> Self::Ok;
        serialize_bytes(&[u8]) -> Self::Ok;
        serialize_none() -> Self::Ok;
        serialize_unit() -> Self::Ok;
        serialize_unit_struct(&'static str) -> Self::Ok;
        serialize_seq(Option<usize>) -> Self::SerializeSeq;
        serialize_tuple(usize) -> Self::SerializeTuple;
        serialize_tuple_struct(&'static str, usize) -> Self::SerializeTupleStruct;
        serialize_tuple_variant(&'static str, u32, &'static str, usize) -> Self::SerializeTupleVariant;
        serialize_map(Option<usize>) -> Self::SerializeMap;
        serialize_struct(&'static str, usize) -> Self::SerializeStruct;
        serialize_struct_variant(&'static str, u32, &'static str, usize) -> Self::SerializeStructVariant;
    }
    fn serialize_some<T: ?Sized + serde::Serialize>(self, _: &T) -> Result<Self::Ok, SerdeError> {
        Err(SerdeError("some".into()))
    }
    fn serialize_newtype_struct<T: ?Sized + serde::Serialize>(self, _: &'static str, _: &T) -> Result<Self::Ok, SerdeError> {
        Err(SerdeError("newtype".into()))
    }
    fn serialize_newtype_variant<T: ?Sized + serde::Serialize>(self, _: &'static str, _: u32, _: &'static str, _: &T) -> Result<Self::Ok, SerdeError> {
        Err(SerdeError("newtype variant".into()))
    }
}

// Feeds one variant identifier to the derived visitor, as a self-describing
// format (text or bytes) or an indexed one (integers) would.
#[derive(Clone)]
enum Ident {
    Str(String),
    Bytes(Vec<u8>),
    U64(u64),
    I64(i64),
}
struct Enum(Ident);
struct Field(Ident);
struct Unit;
impl<'de> serde::Deserializer<'de> for Enum {
    type Error = SerdeError;
    fn deserialize_any<V: serde::de::Visitor<'de>>(self, _: V) -> Result<V::Value, SerdeError> {
        Err(SerdeError("any".into()))
    }
    fn deserialize_enum<V: serde::de::Visitor<'de>>(self, _: &'static str, _: &'static [&'static str], v: V) -> Result<V::Value, SerdeError> {
        v.visit_enum(self)
    }
    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit
        unit_struct newtype_struct seq tuple tuple_struct map struct identifier ignored_any
    }
}
impl<'de> serde::de::EnumAccess<'de> for Enum {
    type Error = SerdeError;
    type Variant = Unit;
    fn variant_seed<S: serde::de::DeserializeSeed<'de>>(self, seed: S) -> Result<(S::Value, Unit), SerdeError> {
        Ok((seed.deserialize(Field(self.0))?, Unit))
    }
}
impl<'de> serde::de::VariantAccess<'de> for Unit {
    type Error = SerdeError;
    fn unit_variant(self) -> Result<(), SerdeError> {
        Ok(())
    }
    fn newtype_variant_seed<S: serde::de::DeserializeSeed<'de>>(self, _: S) -> Result<S::Value, SerdeError> {
        Err(SerdeError("newtype".into()))
    }
    fn tuple_variant<V: serde::de::Visitor<'de>>(self, _: usize, _: V) -> Result<V::Value, SerdeError> {
        Err(SerdeError("tuple".into()))
    }
    fn struct_variant<V: serde::de::Visitor<'de>>(self, _: &'static [&'static str], _: V) -> Result<V::Value, SerdeError> {
        Err(SerdeError("struct".into()))
    }
}
impl<'de> serde::Deserializer<'de> for Field {
    type Error = SerdeError;
    fn deserialize_any<V: serde::de::Visitor<'de>>(self, v: V) -> Result<V::Value, SerdeError> {
        match self.0 {
            Ident::Str(s) => v.visit_str(&s),
            Ident::Bytes(b) => v.visit_bytes(&b),
            Ident::U64(n) => v.visit_u64(n),
            Ident::I64(n) => v.visit_i64(n),
        }
    }
    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option unit
        unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier ignored_any
    }
}

fn rust_reason(ident: Ident) -> Vec<u8> {
    match <Reason as serde::Deserialize>::deserialize(Enum(ident)) {
        Ok(r) => vec![0, REASONS.iter().position(|x| *x == r).unwrap() as u8],
        Err(e) => {
            let mut v = vec![1];
            v.extend(e.0.as_bytes());
            v
        }
    }
}

const NEAR: &[&str] = &["Table", "Syntax", "Escape", "Utf8", "UnknownRoute", "UnknownParameter", "Duplicate", "Missing", "Type", "Placement", "Limit",
    "table", "LIMIT", "Utf-8", "Unknown", "", " ", "Table ", " Table", "`", "Limit\0", "TableSyntax", "é", "\u{fffd}", "0", "11", "\"Table\"", "Placements"];
const PIECES: &[&str] = &["a", "Z", "`", " ", "é", "\u{fffd}", "\n", "\0", "Type", "Unknown", "Route", "😀", "\\", ","];

fn gen_name(rng: &mut Rng) -> String {
    let mut s = String::new();
    if rng.chance(2, 3) {
        s.push_str(rng.pick(NEAR));
    }
    for _ in 0..rng.below(4) {
        if rng.chance(1, 2) {
            s.push_str(rng.pick(PIECES));
        } else if !s.is_empty() && rng.chance(1, 2) {
            let cut = rng.below(s.len() + 1);
            if !s.is_char_boundary(cut) {
                continue;
            }
            s.truncate(cut);
        }
    }
    s
}

fn gen_bytes(rng: &mut Rng) -> Vec<u8> {
    let mut b = if rng.chance(1, 2) { gen_name(rng).into_bytes() } else { vec![] };
    for _ in 0..rng.below(6) {
        match rng.below(6) {
            0 => b.push(0x80 | rng.below(64) as u8),
            1 => b.push(0xc0 | rng.below(64) as u8),
            2 => b.extend([0xe0 | rng.below(16) as u8, 0x80 | rng.below(64) as u8]),
            3 => b.extend([0xf0 | rng.below(16) as u8, 0x90, 0x80]),
            4 => b.push(rng.next() as u8),
            _ => b.extend(rng.pick(NEAR).as_bytes()),
        }
    }
    b
}

// Rust panics on some tables (model.rs:638, reached from Routes::checked
// through destination). Such a call has no answer to compare: count it
// and keep K's answer by class.
fn guard<T>(f: impl FnOnce() -> T) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok()
}

fn k_class(k: &Out) -> String {
    match k {
        Out::Ok(_) => "answered".into(),
        Out::Err(reason, detail, _) => format!("refused {reason} {detail:?}"),
    }
}

// ---- Driver -------------------------------------------------------------------

struct Tally {
    name: &'static str,
    cases: u64,
    ok: u64,
    refused: u64,
    failed: u64,
    panics: u64,
}

impl Tally {
    fn panicked(&mut self, k: &Out, panics: &mut BTreeMap<String, u64>, input: &dyn Fn() -> String) {
        self.panics += 1;
        if self.panics <= 2 {
            eprintln!("RUST PANIC {} (K {})\n  {}", self.name, k_class(k), input());
        }
        *panics.entry(format!("{}: K {}", self.name, k_class(k))).or_default() += 1;
    }
    fn record(&mut self, rust: &Out, k: &Out, input: &dyn Fn() -> String) {
        self.cases += 1;
        if matches!(rust, Out::Ok(_)) {
            self.ok += 1;
        } else {
            self.refused += 1;
        }
        if rust != k {
            self.failed += 1;
            if self.failed <= 5 {
                eprintln!("MODEL MISMATCH {} #{}\n  rust={rust:?}\n  k   ={k:?}\n  {}", self.name, self.failed, input());
            }
        }
    }
}

// Routes::observed or observed_with_static_pages, lookups of URLs drawn
// from the table, then path_visits.
fn observed_case(rng: &mut Rng, mem: &mut Vec<u32>, table: &Table, rows: &[Route], tally: &mut Tally, panics: &mut BTreeMap<String, u64>) {
    let with_pages = rng.chance(1, 2);
    let urls: Vec<String> = (0..1 + rng.below(4)).map(|_| gen_url(rng, table)).collect();
    let rust = guard(|| {
        let r = if with_pages {
            Routes::observed_with_static_pages(rows, static_pages(table, true))
        } else {
            Routes::observed(rows)
        };
        rust_out(
            r.and_then(|x| {
                let mut names = vec![];
                for u in &urls {
                    names.push(x.open(u)?.destination().route().to_string());
                }
                let (a, b) = x.path_visits();
                Ok(format!("{a} {b} {names:?}"))
            }),
            |s| s,
        )
    });
    let cfg = table_cfg(table, with_pages);
    let h = run(mem, 47, urls.join("\n").as_bytes(), &[], &cfg);
    let k = k_out(mem, h, |m, h| {
        let b = k_bytes(m, h);
        let a = u64::from_le_bytes(b[0..8].try_into().unwrap());
        let c = u64::from_le_bytes(b[8..16].try_into().unwrap());
        let mut names = vec![];
        let mut at = 16;
        while at + 8 <= b.len() {
            let n = u64::from_le_bytes(b[at..at + 8].try_into().unwrap()) as usize;
            names.push(String::from_utf8_lossy(&b[at + 8..at + 8 + n]).into_owned());
            at += 8 + n;
        }
        format!("{a} {c} {names:?}")
    });
    match rust {
        Some(rust) => tally.record(&rust, &k, &|| format!("urls {urls:?} config {cfg:?}")),
        None => tally.panicked(&k, panics, &|| format!("urls {urls:?} config {cfg:?}")),
    }
}

fn valid_table(rng: &mut Rng) -> Option<Table> {
    for _ in 0..40 {
        let mut t = gen_table(rng, true);
        let nest = rng.chance(1, 2);
        repair(rng, &mut t, nest);
        let rows = rows_of(&t);
        if guard(|| Routes::with_static_pages(&rows, static_pages(&t, true)).is_ok()) == Some(true) {
            drop(rows);
            return Some(t);
        }
    }
    None
}

fn main() {
    let quota: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(1_000_000);
    let mut rng = Rng(0x4d4f_4445_4c5f_4b31);
    let mut mem = vec![0u32; 65536];
    let mut t: Vec<Tally> = [
        "Routes::new", "Routes::with_static_pages", "Routes::observed", "check_path_patterns",
        "Routes::destination", "Routes::location", "Routes::validate",
        "Reason::serialize", "Reason::deserialize str", "Reason::deserialize bytes",
        "Reason::deserialize u64", "Reason::deserialize i64",
    ]
    .iter()
    .map(|&name| Tally { name, cases: 0, ok: 0, refused: 0, failed: 0, panics: 0 })
    .collect();
    let mut by_reason: BTreeMap<String, u64> = BTreeMap::new();
    let mut panics: BTreeMap<String, u64> = BTreeMap::new();
    std::panic::set_hook(Box::new(|_| {}));

    // Serialize: every variant.
    for (i, r) in REASONS.iter().enumerate() {
        let rust = match serde::Serialize::serialize(r, Capture) {
            Ok((name, index, variant)) => Out::Ok(format!("{name}/{index}/{variant}")),
            Err(e) => Out::Err("serde".into(), e.0, String::new()),
        };
        let h = call(&mut mem, 93, &[i as u8 + 1], &[], "");
        let k = k_out(&mem, h, |m, h| {
            let b = k_bytes(m, h);
            let mut parts = vec![];
            let mut at = 0;
            while at + 8 <= b.len() {
                let n = u64::from_le_bytes(b[at..at + 8].try_into().unwrap()) as usize;
                parts.push(String::from_utf8_lossy(&b[at + 8..at + 8 + n]).into_owned());
                at += 8 + n;
            }
            parts.join("/")
        });
        t[7].record(&rust, &k, &|| format!("variant {i}"));
    }

    // Deserialize: identifiers as text, bytes, unsigned and signed integers.
    for case in 0..quota * 4 {
        let (slot, ident, op, raw) = match case % 4 {
            0 => {
                let s = gen_name(&mut rng);
                (8, Ident::Str(s.clone()), 94, s.into_bytes())
            }
            1 => {
                let b = gen_bytes(&mut rng);
                (9, Ident::Bytes(b.clone()), 95, b)
            }
            2 => {
                let n = match rng.below(4) {
                    0 => rng.below(14) as u64,
                    1 => u64::MAX - rng.below(3) as u64,
                    2 => 1u64 << rng.below(64),
                    _ => rng.next() >> rng.below(64),
                };
                (10, Ident::U64(n), 96, n.to_le_bytes().to_vec())
            }
            _ => {
                let n = match rng.below(4) {
                    0 => rng.below(28) as i64 - 14,
                    1 => i64::MIN + rng.below(3) as i64,
                    2 => i64::MAX - rng.below(3) as i64,
                    _ => (rng.next() as i64) >> rng.below(64),
                };
                (11, Ident::I64(n), 97, n.to_le_bytes().to_vec())
            }
        };
        let want = rust_reason(ident);
        let rust = if want[0] == 0 { Out::Ok(format!("{:?}", want)) } else { Out::Err("serde".into(), String::from_utf8_lossy(&want[1..]).into_owned(), String::new()) };
        let h = call(&mut mem, op, &raw, &[], "");
        let got = if mem[2] == 0 { k_bytes(&mem, h) } else { vec![] };
        let k = if got.first() == Some(&0) { Out::Ok(format!("{:?}", got)) } else { Out::Err("serde".into(), String::from_utf8_lossy(got.get(1..).unwrap_or(&[])).into_owned(), String::new()) };
        t[slot].record(&rust, &k, &|| format!("op {op} input {raw:?}"));
    }

    // Tables, then values against them.
    let mut pool: Vec<Location> = vec![];
    while t[..7].iter().any(|x| x.cases < quota) {
        let clean = rng.chance(1, 2);
        let mut table = gen_table(&mut rng, clean);
        if clean && rng.chance(1, 2) {
            let nest = rng.chance(1, 4);
            repair(&mut rng, &mut table, nest);
        }
        let rows = rows_of(&table);

        // Routes::new and Routes::with_static_pages, with the overlap visits.
        for (slot, with_pages) in [(0, false), (1, true)] {
            if t[slot].cases >= quota {
                continue;
            }
            let rust = guard(|| {
                let r = if with_pages {
                    Routes::with_static_pages(&rows, static_pages(&table, true))
                } else {
                    Routes::new(&rows)
                };
                rust_out(r, |x| format!("visits {}", x.path_visits().0))
            });
            let cfg = table_cfg(&table, with_pages);
            let h = call(&mut mem, 66, &[], &[], &cfg);
            let k = k_out(&mem, h, |m, _| format!("visits {}", m[21]));
            let Some(rust) = rust else {
                t[slot].panicked(&k, &mut panics, &|| format!("config {cfg:?}"));
                continue;
            };
            if let Out::Err(reason, _, _) = &rust {
                *by_reason.entry(format!("table {reason}")).or_default() += 1;
            }
            t[slot].record(&rust, &k, &|| format!("config {cfg:?}"));
        }

        // An observed table and lookups through it.
        if t[2].cases < quota {
            observed_case(&mut rng, &mut mem, &table, &rows, &mut t[2], &mut panics);
        }

        // check_path_patterns over the same rows.
        if t[3].cases < quota {
            let patterns: Vec<PathPattern> = rows.iter().map(|r| PathPattern { name: r.name, pattern: r.pattern, params: r.params }).collect();
            let rust = rust_out(check_path_patterns(&patterns), |_| String::new());
            let cfg = patterns_cfg(&table);
            let h = call(&mut mem, 65, &[], &[], &cfg);
            let k = k_out(&mem, h, |_, _| String::new());
            t[3].record(&rust, &k, &|| format!("config {cfg:?}"));
        }
        drop(rows);

        // Values need checked tables: two, so values cross between them.
        if t[4..7].iter().all(|x| x.cases >= quota) {
            continue;
        }
        let (Some(ta), Some(tb)) = (valid_table(&mut rng), valid_table(&mut rng)) else { continue };
        let rows_a = rows_of(&ta);
        let rows_b = rows_of(&tb);
        let a = Routes::with_static_pages(&rows_a, static_pages(&ta, true)).unwrap();
        let b = Routes::with_static_pages(&rows_b, static_pages(&tb, true)).unwrap();
        let cfg_a = table_cfg(&ta, true);
        let cfg_b = table_cfg(&tb, true);
        let sides: [(&Routes, &Table, &String); 2] = [(&a, &ta, &cfg_a), (&b, &tb, &cfg_b)];
        if t[2].cases < quota {
            observed_case(&mut rng, &mut mem, &ta, &rows_a, &mut t[2], &mut panics);
        }

        // Keep a few values of earlier tables to validate across tables.
        let keep = pool.split_off(pool.len().saturating_sub(4));
        pool = keep;

        // A chain of one nesting row, one to three outlets wide, until it
        // passes 8 levels or 64 destinations.
        if t[5].cases < quota && rng.chance(1, 4) {
            if let Some(r) = ta.nest {
                let spec = &ta.specs[r];
                let mut dest = None;
                for _ in 0..10 {
                    if let Ok(d) = a.destination(spec.name, gen_params(&mut rng, &ta, spec.name)) {
                        dest = Some(d);
                        break;
                    }
                }
                let mut child: Option<Location> = None;
                for _ in 0..10 {
                    let Some(d) = dest.clone() else { break };
                    let mut outlets = BTreeMap::new();
                    if let Some(c) = &child {
                        for o in &spec.outlets {
                            outlets.insert(o.to_string(), c.clone());
                        }
                    }
                    let raw = tree_bytes(d.route(), d.params(), None, &outlets);
                    let r = a.location(d, None, outlets);
                    let rust = rust_out(r.clone(), |v| rust_tree(&v));
                    let h = call(&mut mem, 57, &raw, &[], &cfg_a);
                    let k = k_out(&mem, h, |m, h| k_node(m, get(m, h, 1)));
                    if let Out::Err(reason, _, _) = &rust {
                        *by_reason.entry(format!("location {reason}")).or_default() += 1;
                    }
                    t[5].record(&rust, &k, &|| format!("tree {raw:?} config {cfg_a:?}"));
                    match r {
                        Ok(v) => {
                            pool.push(v.clone());
                            child = Some(v);
                        }
                        Err(_) => break,
                    }
                }
            }
        }

        for _ in 0..8 {
            // destination on generated parameter maps.
            let (x, xt, xcfg) = sides[rng.below(2)];
            let route = gen_route(&mut rng, xt);
            let params = gen_params(&mut rng, xt, route);
            if t[4].cases < quota {
                let rust = rust_out(x.destination(route, params.clone()), |d| rust_dest(&d));
                let mut raw = vec![];
                put_dest(&mut raw, route, &params);
                let h = call(&mut mem, 56, &raw, &[], xcfg);
                let k = k_out(&mem, h, k_dest);
                if let Out::Err(reason, _, _) = &rust {
                    *by_reason.entry(format!("destination {reason}")).or_default() += 1;
                }
                t[4].record(&rust, &k, &|| format!("route {route:?} params {params:?} config {xcfg:?}"));
            }

            // location from checked parts, mostly of the same table.
            if t[5].cases < quota {
                let (src, st, _) = if rng.chance(4, 5) { (x, xt, xcfg) } else { sides[rng.below(2)] };
                let mains: Vec<&'static str> = st.specs.iter().filter(|s| s.places.contains(&Place::Main)).map(|s| s.name).collect();
                let mut dest = None;
                for _ in 0..6 {
                    let r = if !mains.is_empty() && rng.chance(4, 5) { rng.pick(&mains) } else { gen_route(&mut rng, st) };
                    if let Ok(d) = src.destination(r, gen_params(&mut rng, st, r)) {
                        dest = Some(d);
                        break;
                    }
                }
                let Some(dest) = dest else { continue };
                let row = st.specs.iter().find(|s| s.name == dest.route());
                let context = if rng.chance(1, 2) {
                    None
                } else {
                    let name = match row {
                        Some(s) if !s.contexts.is_empty() && rng.chance(3, 4) => {
                            if s.default_context.is_some() && rng.chance(1, 2) { s.default_context.unwrap() } else { rng.pick(&s.contexts) }
                        }
                        _ => gen_route(&mut rng, st),
                    };
                    let params = if rng.chance(1, 2) { BTreeMap::new() } else { gen_params(&mut rng, st, name) };
                    src.destination(name, params).ok()
                };
                let mut outlets = BTreeMap::new();
                for _ in 0..rng.below(4) {
                    if pool.is_empty() {
                        break;
                    }
                    let name = match row {
                        Some(s) if !s.outlets.is_empty() && rng.chance(4, 5) => rng.pick(&s.outlets),
                        _ => rng.pick(OUTLETS),
                    };
                    let fits: Vec<usize> = (0..pool.len())
                        .filter(|&i| first(xt, pool[i].destination().route()).is_some_and(|s| s.places.contains(&Place::Outlet(name))))
                        .collect();
                    let child = if !fits.is_empty() && rng.chance(3, 4) {
                        pool[rng.pick(&fits)].clone()
                    } else if rng.chance(1, 2) {
                        pool[pool.len() - 1].clone()
                    } else {
                        pool[rng.below(pool.len())].clone()
                    };
                    outlets.insert(name.to_string(), child);
                }
                let raw = tree_bytes(dest.route(), dest.params(), context.as_ref(), &outlets);
                let shown = format!("{raw:?}");
                let r = x.location(dest, context, outlets);
                let rust = rust_out(r.as_ref().map(|v| v.clone()).map_err(|e| e.clone()), |v| rust_tree(&v));
                let h = call(&mut mem, 57, &raw, &[], xcfg);
                let k = k_out(&mem, h, |m, h| k_node(m, get(m, h, 1)));
                if let Out::Err(reason, _, _) = &rust {
                    *by_reason.entry(format!("location {reason}")).or_default() += 1;
                }
                t[5].record(&rust, &k, &|| format!("tree {shown} config {xcfg:?}"));
                if let Ok(v) = r {
                    pool.push(if rng.chance(1, 6) { v.with_fragment(Some(rng.pick(&["a b", "x", "#", "é"]))) } else { v });
                }
            }

            // validate a value checked by either table.
            if t[6].cases < quota && !pool.is_empty() {
                let v = pool[rng.below(pool.len())].clone();
                let (x, _, xcfg) = sides[rng.below(2)];
                let rust = rust_out(x.validate(&v), |_| String::new());
                let mut raw = vec![];
                put_tree(&mut raw, &v);
                let h = call(&mut mem, 63, &raw, &[], xcfg);
                let k = k_out(&mem, h, |_, _| String::new());
                if let Out::Err(reason, _, _) = &rust {
                    *by_reason.entry(format!("validate {reason}")).or_default() += 1;
                }
                t[6].record(&rust, &k, &|| format!("tree {raw:?} config {xcfg:?}"));
            }
        }
    }

    let mut failed = 0;
    let mut one_sided = vec![];
    for x in &t {
        println!("{}: {} cases, {} answered, {} refused, {} failed, {} Rust panics not compared", x.name, x.cases, x.ok, x.refused, x.failed, x.panics);
        failed += x.failed;
        if x.name != "Reason::serialize" && x.name != "Reason::deserialize i64" && (x.ok == 0 || x.refused == 0) {
            one_sided.push(x.name);
        }
    }
    for (k, n) in &by_reason {
        println!("refused {k}: {n}");
    }
    for (k, n) in &panics {
        println!("rust panicked, {k}: {n}");
    }
    let total: u64 = t.iter().map(|x| x.cases).sum();
    println!("fuzz_model {} matched {failed} failed (total {total})", total - failed);
    if !one_sided.is_empty() {
        println!("one-sided entry points: {one_sided:?}");
    }
    if failed != 0 || !one_sided.is_empty() {
        std::process::exit(1);
    }
}
