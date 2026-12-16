use super::text::number as decimal;
use super::wire::{MAX_LEVELS, MAX_NODES};
use super::*;
use crate::wire::codec::{Reader, Writer};
pub fn literal(v: f64, unit: Unit) -> String {
    let mut s = String::new();
    value(v, unit, &mut s);
    s
}
pub fn scan(s: &[u8]) -> (usize, Option<Node>) {
    let mut r = Reader::new(s);
    let tree = raw(&mut r);
    (r.position(), tree)
}
pub fn wire(n: &Node) -> Vec<u8> {
    let mut w = Writer::new();
    wire::encode(&Entry::Tree(n.clone()), &mut w);
    w.into_vec()
}
pub fn authored(n: &Node) -> bool {
    wire::within_author_limits(n)
}
pub fn folded(n: Node) -> Node {
    simplify::simplify(n)
}
pub fn owner(text: &str) -> (bool, bool, bool) {
    let trigger = text.contains(env::KEYBOARD_BOTTOM)
        || env::reads_local_region(text)
        || (text.contains(env::LOCAL_PREFIX) && text.contains(','));
    let math = parse::names_math(text);
    (
        math,
        trigger && math,
        owner::expression(text, true).is_some(),
    )
}
pub fn substitution(text: &str) -> (Option<bool>, Option<bool>) {
    (parse::substitutes(text).ok(), owner::substitutes(text).ok())
}
pub fn sub(d: Dimension, env: &Env, b: Option<f64>) -> Option<f64> {
    substitute::value(d, env, b)
}
pub fn fallback(text: &str) -> Vec<u8> {
    let mut w = Writer::new();
    Comparison::substitution(text, StyleId::Width).encode(&mut w);
    w.into_vec()
}
pub fn css(n: &Node) -> String {
    let mut out = String::new();
    text::math_function(n, &mut out);
    out
}
pub fn substituted(text: &str) -> Option<String> {
    substitute::substitute(text, &Env::new(0., 0., 0., 0.))
}
pub fn parsed(s: &str) -> Option<Node> {
    parse::tree(s)
}
pub fn decision(s: &str) -> u64 {
    reason(parse::parse(s))
}
pub fn owner_decision(s: &str, check_owner: bool) -> u64 {
    let found = if check_owner { owner::substitutes(s) } else { parse::substitutes(s) };
    reason(found.map(|yes| (!yes).then_some(())))
}
fn reason<T>(outcome: Result<Option<T>, Refused>) -> u64 {
    use parse::refusal::*;
    match outcome {
        Ok(Some(_)) => 0,
        Ok(None) => 64,
        Err(Refused::Env(e)) => 33 + e as u64,
        Err(Refused::Comparison(why)) => {
            let reasons = [
                RELATIVE,
                UNITLESS,
                NOT_A_LENGTH,
                FUNCTION,
                VAR,
                VAR_FALLBACK,
                NONE,
                CLAMP_ARITY,
                EMPTY,
                SPACING,
                PRODUCT,
                SYNTAX,
                TOP_SUM,
                DEPTH,
                SIZE,
                FALLBACK,
                RELATIVE_FALLBACK,
                TOO_LONG,
            ];
            if let Some(i) = reasons.iter().position(|&x| x == why) {
                return 1 + i as u64;
            }
            use env::EnvRefusal::*;
            let e = [IndexCount, IndexForm, IndexRange, UnknownVariable, Unlinked];
            49 + e.iter().position(|x| x.reason() == why).unwrap() as u64
        }
    }
}
pub fn flags(n: &Node) -> u64 {
    let c = Comparison::intern(n.clone());
    let mut f = u64::from(c.has_percent()) + 2 * u64::from(c.reads_rem());
    if n.any(&|x| matches!(x, Node::Value(_, Unit::Viewport(_)))) {
        f |= 4
    }
    if n.any(&|x| matches!(x, Node::Value(_, Unit::Container(_)))) {
        f |= 8
    }
    if n.any(&|x| matches!(x, Node::Env(_))) {
        f |= 16
    }
    let env = Env::new(1., 2., 3., 4.);
    for (i, e) in Edge::ALL.into_iter().enumerate() {
        if c.reads_local_edge(e) {
            f |= 256 << i
        }
        if c.reads(e, &env) {
            f |= 4096 << i
        }
    }
    f
}
pub fn compact(n: Node) -> [u64; 3] {
    use Dimension::*;
    match dimension(n) {
        Points(x) => [2, x.to_bits().into(), 0],
        Percent(x) => [3, x.to_bits().into(), 0],
        Calc(p, x) => [4, p.to_bits().into(), x.to_bits().into()],
        Env(e, x) => [5, x.to_bits().into(), e as u64],
        Region(r, e, x) => [6, x.to_bits().into(), 16 + 4 * r as u64 + e as u64],
        Segment(v, i, j, x) => [
            7,
            x.to_bits().into(),
            8 + v as u64 + 256 * i as u64 + 65536 * j as u64,
        ],
        Viewport(u, x) => [8, x.to_bits().into(), u as u64],
        Compare(_) => [9, 0, 0],
        _ => unreachable!(),
    }
}
pub fn owner_css(text: &str, bind: bool) -> Option<String> {
    owner::expression(text, bind).map(|n| css(&n))
}
pub fn local_reads(text: &str) -> u64 {
    let c = Comparison::substitution(text, StyleId::Width);
    let mut flags = u64::from(c.reads_local());
    for e in Edge::ALL {
        if c.reads_local_edge(e) {
            flags |= 2 << e as u32;
        }
    }
    flags
}
pub fn signs() -> Vec<u8> {
    let mut bytes = vec![];
    for id in StyleId::ALL {
        bytes.push(u8::from(nonnegative_row(id)));
        for (v, m) in [
            (Dimension::Points(-1.), false),
            (Dimension::Percent(-1.), true),
            (Dimension::Points(f32::INFINITY), false),
        ] {
            let code = match signed(id, v, m) {
                Ok(Dimension::Percent(0.)) => 1,
                Ok(_) => 0,
                Err(_) if !m && !nonnegative_row(id) => 3,
                Err(crate::StyleValueError::WrongKind {
                    expected: "nonnegative finite length or percentage",
                    ..
                }) => 3,
                Err(_) => 2,
            };
            bytes.push(code);
        }
    }
    bytes
}
pub fn local_points(n: &Node) -> Option<u32> {
    let mut env = Env::new(0., 0., 0., 0.);
    env.local = Some([2., 3., 5., 7.]);
    let c = Comparison::intern(n.clone());
    if let Some(Dimension::Points(x)) = c.localized(&env) {
        Some(x.to_bits())
    } else {
        None
    }
}
pub fn auto(s: &str) -> bool {
    parse::is_keyword(s, "auto")
}
pub fn entry(bytes: &[u8]) -> [u64; 4] {
    use crate::DecodeError::*;
    let mut r = Reader::new(bytes);
    let mut result = match Comparison::decode(&mut r, StyleId::Width) {
        Ok(_) => [1, 0, 0, 0],
        Err(InvalidComparison) => [0, 0, 0, 0],
        Err(Truncated { needed, available }) => [2, 0, needed as u64, available as u64],
        Err(StringTooLong(n)) => [3, 0, n as u64, 0],
        Err(InvalidUtf8) => [4, 0, 0, 0],
        _ => unreachable!(),
    };
    result[1] = r.position() as u64;
    result
}
pub fn snapshot(n: &Node) -> Option<f64> {
    Comparison::intern(n.clone()).wide(&Env::new(0., 0., 0., 0.), Some(100.))
}
pub fn mode(s: &str, mode: u32) -> Option<Vec<u8>> {
    let c = match mode {
        1 => parse::grid(s, false),
        7 => parse::grid(s, true),
        2 => parse::font_length(s, StyleId::FontSize),
        6 => parse::font_length(s, StyleId::LineHeight),
        _ => return None,
    }?;
    Some(wire(c.node()?))
}
pub fn project(text: &str) -> Option<u64> {
    let mut e=Env::new(1.,2.,3.,4.);
    e.cols=2;
    e.rows=1;
    let r=env::Rect{x:16777216.,y:10.,width:1.,height:5.};
    e.segments=vec![r,r];
    e.titlebar_area=Some(r);
    e.regions=Some([[5.,6.,7.,8.];5]);
    e.local=Some([9.,10.,11.,12.]);
    let n=parsed(text)?;
    let v=n.value(&e,None).map(f64::to_bits);
    // Compare the cell reader's projection against a single leaf.
    if matches!(n,Node::Env(_)) {
        let w=sample_cell(&n,&e);
        assert_eq!(v,w);
    }
    v
}

pub fn resolve(text: &str) -> u64 {
    let c=Comparison::substitution(text,StyleId::Width);
    match c.substituted(&Env::new(0.,0.,0.,0.)) {
        Some(Dimension::Points(x))=>1+((x.to_bits() as u64)<<32),
        Some(Dimension::Auto)=>3,
        None=>0,
        _=>4
    }
}
pub fn missing(text: &str) -> bool {
    Comparison::intern(parsed(text).unwrap()).undefined(&Env::new(0.,0.,0.,0.))
}
pub fn font_entry(bytes: &[u8], line: bool) -> (u32,usize) {
    let mut r=Reader::new(bytes);
    let id=if line {StyleId::LineHeight} else {StyleId::FontSize};
    let status=match Comparison::decode_font(&mut r,id) {
        Ok(_)=>1,
        Err(crate::DecodeError::InvalidComparison)=>0,
        Err(crate::DecodeError::InvalidRelativeLength)=>2,
        Err(e)=>panic!("{e:?}"),
    };
    (status,r.position())
}
pub fn sub_comparison(s:&str, basis: Option<f64>) -> Option<u64> {
    let c=Comparison::intern(parsed(s).unwrap());
    let mut env=Env::new(1.,2.,3.,4.);
    env.local=Some([4.,3.,2.,1.]);
    sub(Dimension::Compare(c),&env,basis).map(f64::to_bits)
}
pub fn grid_edge(count: usize) -> (Option<u64>, Option<String>) {
    let mut e = Env::new(0., 0., 0., 0.);
    e.cols = 2;
    e.rows = 1;
    e.segments = vec![env::Rect {x: 1., y: 2., width: 3., height: 4.}; count];
    let css = "env(viewport-segment-width 1 0, 7px)";
    let n = parsed("calc(env(viewport-segment-width 1 0))").unwrap();
    (n.value(&e, None).map(f64::to_bits), substitute::substitute(css, &e))
}
pub fn live_owner(text: &str) -> Option<String> {
    let c = Comparison::substitution(text, StyleId::Width);
    match c.resolve_substituted(&Env::new(0.,0.,0.,0.))? {
        Dimension::Compare(v) => { let mut s=String::new(); v.css(&mut s); Some(s) },
        _ => None,
    }
}

pub fn wire_ids(text: &str) -> Vec<(bool, usize)> {
    let bytes = fallback(text);
    let no_percent = StyleId::ALL.into_iter().find(|row| row.refuses_percent()).unwrap();
    [StyleId::Width, no_percent].into_iter().map(|row| {
        let start = Comparison::substitution("before marker", row).identity();
        let accepted = Comparison::decode(&mut Reader::new(&bytes), row).is_ok();
        let end = Comparison::substitution("after marker", row).identity();
        (accepted, end - start)
    }).collect()
}
