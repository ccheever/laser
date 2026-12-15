//! Test-only Rust surface. No original wire object code is linked.
#[allow(dead_code)]
mod k {
    include!(concat!(env!("TMPDIR"), "/abi/production.rs"));
}
#[link(name = "wire", kind = "static")]
extern "C" {}
include!(concat!(env!("TMPDIR"), "/integration/decls.rs"));
mod tape;
use exact_engine_wire::CumulativeBudget;
use tape::Tape;
mod read;
use read::Read;
mod graph;
pub use graph::*;
mod math;
pub use math::*;
mod streams;
pub use streams::*;
mod style;
pub use style::*;
macro_rules! exports {($($n:ident),*)=>{$(pub mod $n {pub use super::*;})*};}
exports!(
    format,
    codec,
    stream,
    style_preset,
    cells,
    math_layout,
    vocab
);
type Res<T> = Result<T, WireError>;
fn ok(x: u32) -> Res<()> {
    if x == 0 {
        Ok(())
    } else {
        Err(ERRORS[x as usize - 1])
    }
}
fn finish(mut b: Vec<u8>, i: k::SwIO) -> Res<Vec<u8>> {
    ok(i.err)?;
    b.truncate(i.p as usize);
    Ok(b)
}
fn string(b: &[u8]) -> String {
    std::str::from_utf8(b).unwrap().to_owned()
}
fn span(b: &[u8], s: u64) -> &[u8] {
    &b[s as u32 as usize..][..(s >> 32) as usize]
}
fn whole(b: &[u8]) -> u64 {
    (b.len() as u64) << 32
}
fn id(x: u32) -> Option<u8> {
    (x != 255).then_some(x as u8)
}
impl Profile {
    pub fn magic(self) -> [u8; 4] {
        k::sw_magic(self == Self::Sandboxed).unwrap().to_le_bytes()
    }
    pub fn max_depth(self) -> usize {
        k::sw_max_depth(self == Self::Sandboxed).unwrap() as usize
    }
}
impl NodeKind {
    pub fn is_first_party_only(self) -> bool {
        k::sw_first_only(self as u32).unwrap()
    }
    pub fn is_reserved_unrendered(self) -> bool {
        k::sw_reserved(self as u32).unwrap()
    }
}
impl MathFn {
    pub fn from_name(n: &str) -> Option<Self> {
        Self::from_tag(k::sw_math_name(n.as_bytes()).unwrap() as u8)
    }
}
impl NumFmt {
    pub fn from_name(n: &str) -> Option<Self> {
        Self::from_tag(k::sw_fmt_name(n.as_bytes()).unwrap() as u8)
    }
}
pub fn node_kind_from_rendered_name(n: &str) -> Option<NodeKind> {
    NodeKind::from_tag(k::sw_rendered(n.as_bytes()).unwrap() as u8)
}
pub fn is_reserved_unrendered_kind_name(n: &str) -> bool {
    k::sw_reserved_name(n.as_bytes()).unwrap()
}
pub fn is_wire_container(n: NodeKind) -> bool {
    k::sw_container(n as u32).unwrap()
}
pub fn is_wire_container_name(n: &str) -> bool {
    k::sw_container_name(n.as_bytes()).unwrap()
}
pub fn chart_mark_from_name(n: &str) -> Option<u8> {
    id(k::sw_chart(n.as_bytes()).unwrap())
}
pub fn compute_skeleton_id(bytes: &[u8]) -> u64 {
    k::sw_skeleton_id(bytes).unwrap()
}
pub fn canonical_f64(x: f64) -> f64 {
    f64::from_bits(k::sw_canonical(x.to_bits()).unwrap())
}
pub fn canonical_eq(x: f64, y: f64) -> bool {
    k::sw_equal(x.to_bits(), y.to_bits()).unwrap()
}
pub fn format_number(x: f64, f: NumFmt) -> String {
    let mut b = [0; 512];
    let n = k::sw_print(x.to_bits(), f as u32, &mut b).unwrap();
    string(&b[..n as usize])
}
pub fn format_canonical_json_number(x: f64) -> String {
    let mut b = [0; 512];
    let n = k::sw_json(x.to_bits(), &mut b).unwrap();
    string(&b[..n as usize])
}
pub fn encode_widget_event_json(fields: &[(&str, &ScalarValue)]) -> Res<String> {
    let mut t = Tape::default();
    for (n, v) in fields {
        t.text(n);
        t.val(v)
    }
    let mut b = vec![0; 4097];
    let a = k::sw_event_json(&t.data, &t.words, &mut b).unwrap();
    Ok(string(&finish(b, a)?))
}
pub fn encode_length_prefixed_event(n: &str, p: &str) -> Res<Vec<u8>> {
    let mut b = vec![0; 6 + n.len() + p.len()];
    let a = k::sw_event_encode(n.as_bytes(), p.as_bytes(), &mut b).unwrap();
    finish(b, a)
}
pub fn decode_length_prefixed_event(b: &[u8]) -> Res<(String, String)> {
    let mut p = [0; 2];
    ok(k::sw_event_decode(b, &mut p).unwrap())?;
    Ok((string(span(b, p[0])), string(span(b, p[1]))))
}
fn encode(p: Profile, f: &Frame, checked: bool) -> Res<Vec<u8>> {
    let mut t = Tape::default();
    t.frame(f);
    let mut b = vec![0; 8 + t.words.len() * 8 + t.data.len()];
    let mut stack = vec![0; t.words.len() + 18];
    let a = k::sw_encode(
        &t.data,
        &mut t.words,
        p == Profile::Sandboxed,
        checked,
        &mut b,
        &mut stack,
    )
    .unwrap();
    finish(b, a)
}
pub fn encode_frame(p: Profile, f: &Frame) -> Vec<u8> {
    encode(p, f, false).unwrap()
}
pub fn try_encode_frame(p: Profile, f: &Frame) -> Res<Vec<u8>> {
    encode(p, f, true)
}
fn decode(b: &[u8], q: &mut CumulativeBudget, sandbox: bool) -> Res<Frame> {
    let [bytes, text, alloc, items, strings] = q.sw_credits();
    let mut budget = k::SwBudget {
        bytes: bytes as _,
        text: text as _,
        alloc: alloc as _,
        items: items as _,
        strings: strings as _,
    };
    let mut words = vec![0; b.len() * 2 + 32];
    let a = k::sw_decode(b, sandbox, &mut budget, &mut words).unwrap();
    q.sw_commit([
        budget.bytes as _,
        budget.alloc as _,
        budget.items as _,
        budget.strings as _,
    ]);
    ok(a.err)?;
    Ok(Read::new(b, &words[..a.p as usize]).frame())
}
pub fn decode_x3rs(b: &[u8], q: &mut CumulativeBudget) -> Res<Frame> {
    decode(b, q, false)
}
pub fn decode_x3wd(b: &[u8], q: &mut CumulativeBudget) -> Res<Frame> {
    decode(b, q, true)
}
