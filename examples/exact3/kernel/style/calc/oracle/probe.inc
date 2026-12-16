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
