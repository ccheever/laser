// Rust ABI and ownership conversions for the integration run only.
extern crate alloc;
pub use exact_location as loc;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value as V};
use std::{
    fmt,
    ops::Deref,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
};
mod k {
    include!("route.rs");
}
include!("types.rs");
mod project;
pub use project::*;
#[cfg(test)]
mod location;
#[cfg(test)]
mod table;

type Response = (V, Vec<u32>, usize);
const ABI_WORDS: usize = u32::MAX as usize;

fn capacity() -> CheckError {
    let mut dst = [0u8; 128];
    let n = k::route_capacity(&mut dst).expect("fixed refusal buffer") as usize;
    serde_json::from_slice(&dst[..n]).expect("K capacity error")
}

fn try_wire(req: V, saved: &[u32], limit: usize) -> Result<Response, CheckError> {
    let src = serde_json::to_vec(&req).unwrap();
    // Keep the starting estimate modest for large tables. Retry up to the
    // full ABI range, including the final non-power-of-two increment.
    let estimate = src.len().saturating_mul(24).min(1 << 26);
    let mut words = estimate.saturating_add(saved.len()).saturating_add(1024).clamp(2048, limit);
    if saved.len() > limit || src.len() > u32::MAX as usize {
        return Err(capacity());
    }
    loop {
        let mut h = Vec::new();
        let mut dst = Vec::new();
        h.try_reserve_exact(words).map_err(|_| capacity())?;
        dst.try_reserve_exact(words).map_err(|_| capacity())?;
        h.resize(words, 0u32);
        dst.resize(words, 0u8);
        h[..saved.len()].copy_from_slice(saved);
        let call = if saved.is_empty() {
            k::route_run
        } else {
            k::route_again
        };
        let n = call(&src, &mut dst, &mut h).unwrap() as usize;
        if n > 0 {
            let visits = h[7] as usize;
            h.truncate(h[4] as usize);
            let value = serde_json::from_slice(&dst[..n]).unwrap();
            return Ok((value, h, visits));
        }
        if words == limit {
            return Err(capacity());
        }
        words = words.saturating_mul(2).min(limit);
    }
}
// Infallible signatures require a representable loan and host memory.
fn wire(req: V, saved: &[u32]) -> Response {
    try_wire(req, saved, ABI_WORDS).expect("infallible route call exceeded ABI memory")
}

fn decode<T: DeserializeOwned>(v: V) -> T {
    serde_json::from_value(v).unwrap()
}
fn call<T: DeserializeOwned>(req: V) -> T {
    decode(wire(req, &[]).0)
}
fn answer<T: DeserializeOwned, E: DeserializeOwned>(v: V) -> Result<T, E> {
    if v.get("message").is_some() {
        Err(decode(v))
    } else {
        Ok(decode(v))
    }
}
fn string(op: &str, a: &str) -> String {
    call(json!({"op":op,"arg":a}))
}
pub fn canonical(a: &str) -> String {
    string("canonical", a)
}
pub fn location_of(a: &str) -> String {
    string("location", a)
}
pub fn fragment_of(a: &str) -> String {
    string("fragment", a)
}
pub fn fragment_id(a: &str) -> Option<String> {
    call(json!({"op":"fragment_id","arg":a}))
}
pub fn encode_uri_component(a: &str) -> String {
    string("component", a)
}
pub fn encode_route_segment(a: &str) -> Result<String, PathError> {
    answer(call(json!({"op":"segment","arg":a})))
}
pub fn protocol_location_of(a: &str, name: &str, t: &str) -> Option<String> {
    call(json!({"op":"protocol","arg":a,"name":name,"template":t}))
}
pub fn search_param(e: &Entry, name: &str) -> String {
    call(json!({"op":"search","arg":e.url,"name":name}))
}
impl Entry {
    pub fn location(&self) -> String {
        call(json!({"op":"entry_location","arg":self}))
    }
}

impl Params {
    pub const fn new() -> Self {
        Self(Vec::new())
    }
    fn slot(&self, name: &str) -> (usize, bool) {
        let keys: Vec<_> = self.0.iter().flat_map(|(k, v)| [k, v]).collect();
        call(json!({"op":"slot","arg":keys,"name":name}))
    }
    pub fn get(&self, name: &str) -> Option<&String> {
        let (i, found) = self.slot(name);
        found.then(|| &self.0[i].1)
    }
    pub fn insert(&mut self, name: String, value: String) -> Option<String> {
        let args: Vec<_> = self.0.iter().flat_map(|(k, v)| [k, v]).collect();
        let (old, items): (Option<String>, Vec<String>) =
            call(json!({"op":"insert","arg":args,"name":name,"value":value}));
        let mut pairs = items.into_iter();
        self.0 = std::iter::from_fn(|| Some((pairs.next()?, pairs.next()?))).collect();
        old
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&String, &String)> + ExactSizeIterator {
        self.0.iter().map(|(k, v)| (k, v))
    }
}

pub struct PatternIndex {
    image: Vec<u32>,
    fallback: Option<usize>,
}
impl PatternIndex {
    pub fn fallback(&self) -> Option<usize> {
        self.fallback
    }
    pub fn lookup(&self, url: &str, mut visit: impl FnMut()) -> Option<usize> {
        let (v, _, n) = wire(json!({"op":"lookup","arg":url}), &self.image);
        for _ in 0..n {
            visit()
        }
        decode(v)
    }
}
impl Table {
    pub fn param_names(&self) -> Vec<&str> {
        let refs: Vec<(usize, usize, usize)> = call(json!({"op":"name_refs","table":self}));
        refs.into_iter()
            .map(|(i, a, b)| &self.routes[i].pattern[a..b])
            .collect()
    }
    pub fn tab_names(&self) -> Vec<&str> {
        let refs: Vec<usize> = call(json!({"op":"tab_refs","table":self}));
        refs.into_iter()
            .map(|i| self.routes[i].name.as_str())
            .collect()
    }
    pub fn check(&self) -> Result<(), CheckError> {
        let (v, _, _) = try_wire(json!({"op":"check","table":self}), &[], ABI_WORDS)?;
        decode::<Option<CheckError>>(v).map_or(Ok(()), Err)
    }
    pub fn matches(&self, a: &str) -> Option<Match> {
        call(json!({"op":"match","table":self,"arg":a}))
    }
    pub fn matches_pattern(&self, a: &str) -> Option<Match> {
        call(json!({"op":"pattern","table":self,"arg":a}))
    }
    pub fn chain(&self, a: &str) -> Vec<Destination> {
        call(json!({"op":"chain","table":self,"arg":a}))
    }
    pub fn path(&self, name: &str, args: &[&str]) -> Result<String, PathError> {
        answer(call(
            json!({"op":"path","table":self,"name":name,"arg":args}),
        ))
    }
    pub fn pattern_index(&self, mut visit: impl FnMut()) -> PatternIndex {
        let (v, image, n) = wire(
            json!({"op":"publish","table":self,"pattern_index":true}),
            &[],
        );
        for _ in 0..n {
            visit()
        }
        PatternIndex {
            image,
            fallback: decode(v),
        }
    }
    pub fn pattern_indices<'a>(
        &self,
        urls: impl IntoIterator<Item = &'a str>,
        mut visit: impl FnMut(),
    ) -> Vec<Option<usize>> {
        let args: Vec<_> = urls.into_iter().collect();
        let v: V = call(json!({"op":"indices","table":self,"arg":args}));
        for _ in 0..v["visits"].as_u64().unwrap() {
            visit()
        }
        decode(v["indices"].clone())
    }
}

#[derive(Default)]
pub struct TableWork {
    checks: AtomicUsize,
    visits: AtomicUsize,
}
impl TableWork {
    pub fn counts(&self) -> (usize, usize) {
        (
            self.checks.load(Ordering::Relaxed),
            self.visits.load(Ordering::Relaxed),
        )
    }
}
pub struct CheckedTable {
    table: Table,
    image: Vec<u32>,
    work: Arc<TableWork>,
}
impl Deref for CheckedTable {
    type Target = Table;
    fn deref(&self) -> &Table {
        &self.table
    }
}
impl CheckedTable {
    pub fn new(table: Table, indexed: bool) -> Result<Self, CheckError> {
        Self::observed(table, indexed, Arc::default())
    }
    pub fn observed(table: Table, indexed: bool, work: Arc<TableWork>) -> Result<Self, CheckError> {
        let (v, image, n) = try_wire(
            json!({"op":"publish","table":table,"checked":true,"indexed":indexed}),
            &[],
            ABI_WORDS,
        )?;
        work.checks.fetch_add(image[8] as usize, Ordering::Relaxed);
        work.visits.fetch_add(n, Ordering::Relaxed);
        let _: Option<usize> = answer(v)?;
        Ok(Self { table, image, work })
    }
    fn ask<T: DeserializeOwned>(&self, q: V) -> T {
        let (v, _, n) = wire(q, &self.image);
        self.work.visits.fetch_add(n, Ordering::Relaxed);
        decode(v)
    }
    pub fn matches(&self, a: &str) -> Option<Match> {
        self.ask(json!({"op":"match","arg":a}))
    }
    pub fn matches_pattern(&self, a: &str) -> Option<Match> {
        self.ask(json!({"op":"pattern","arg":a}))
    }
    pub fn index_named(&self, a: &str) -> Option<usize> {
        self.ask(json!({"op":"named","arg":a}))
    }
    pub fn launch(&self, a: &str, rooted: bool) -> (Router, Option<Refusal>) {
        let verb = if rooted { "launch_rooted" } else { "launch" };
        self.ask::<Vec<_>>(json!({"op":"run","steps":[{"verb":verb,"arg":a}]}))
            .remove(0)
    }
}

fn transition(t: &Table, r: Router, step: V) -> (Router, Option<Refusal>) {
    match try_wire(
        json!({"op":"run","table":t,"router":r,"steps":[step]}),
        &[],
        ABI_WORDS,
    ) {
        Ok((v, _, _)) => decode::<Vec<_>>(v).remove(0),
        Err(e) => (r, Some(Refusal { message: e.message })),
    }
}
impl Router {
    pub fn launch(t: &Table, a: &str) -> (Self, Option<Refusal>) {
        transition(t, Self::default(), json!({"verb":"launch","arg":a}))
    }
    pub fn launch_rooted(t: &Table, a: &str) -> (Self, Option<Refusal>) {
        transition(t, Self::default(), json!({"verb":"launch_rooted","arg":a}))
    }
}
macro_rules! verb{
    ($($f:ident),*)=>{$(
        pub fn $f(t:&Table,r:Router,a:&str)->(Router,Option<Refusal>){
            transition(t,r,json!({"verb":stringify!($f),"arg":a}))
        }
    )*}
}
verb!(root, open, push, replace, reset, select, go);
pub fn replace_entity(t: &Table, r: Router, a: &str, q: &[&str]) -> (Router, Option<Refusal>) {
    transition(t, r, json!({"verb":"replace_entity","arg":a,"queries":q}))
}
pub fn back(t: &Table, r: Router) -> (Router, Option<Refusal>) {
    transition(t, r, json!({"verb":"back"}))
}
pub fn dismiss_group(t: &Table, r: Router, id: u64) -> (Router, Option<Refusal>) {
    transition(t, r, json!({"verb":"dismiss_group","arg":id}))
}
pub fn dismiss(
    t: &Table,
    r: Router,
    ps: &[StackPresentation],
    w: WidthClass,
) -> (Router, Option<Refusal>) {
    transition(
        t,
        r,
        json!({"verb":"dismiss","presentations":project::tags(ps),"width":ViewportGeometry::from_width_class(w).width_px}),
    )
}
pub fn validate_restored(t: &Table, r: &Router) -> Result<(), Refusal> {
    let (v, _, _) = try_wire(
        json!({"op":"validate","router":r,"table":t}),
        &[],
        ABI_WORDS,
    )
    .map_err(|e| Refusal { message: e.message })?;
    decode::<Option<Refusal>>(v).map_or(Ok(()), Err)
}
fn positions(r: &Router, name: &str) -> (usize, usize, Vec<usize>) {
    call(json!({"op":"borrow","router":r,"arg":name}))
}
pub fn stack(r: &Router) -> &[Entry] {
    r.tabs
        .get(positions(r, "").0)
        .map(|t| t.stack.as_slice())
        .unwrap_or_default()
}
pub fn top(r: &Router) -> Option<&Entry> {
    stack(r).last()
}
pub fn depth(r: &Router) -> usize {
    positions(r, "").1
}
pub fn params<'a>(r: &'a Router, name: &str) -> Vec<&'a str> {
    let (i, _, ids) = positions(r, name);
    ids.into_iter()
        .map(|j| r.tabs[i].stack[j].params[name].as_str())
        .collect()
}
