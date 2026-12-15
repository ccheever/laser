use crate::{Op, Vocab};
fn run(src: &str, ops: &[Op], vocab: &Vocab, mode: u32) -> Option<(String, usize)> {
    super::drive(src, ops, vocab, &crate::params::NONE, mode)
        .ok()
        .flatten()
        .map(|(e, n)| (e.text, n))
}
fn stepped(src: &str, ops: &[Op], vocab: &Vocab) -> Option<String> {
    run(src, ops, vocab, 4).map(|r| r.0)
}
fn added(src: &str, ops: &[Op], vocab: &Vocab) -> Option<(String, usize)> {
    run(src, ops, vocab, 5)
}
fn mixed(src: &str, ops: &[Op], vocab: &Vocab) -> Option<String> {
    run(src, ops, vocab, 6).map(|r| r.0)
}
