use super::{
    ca::{ask, k},
    post_input::Posts,
    Sink, TypeError,
};
use contract_syntax::{File, Span};
use std::collections::BTreeSet;
pub(super) fn check_targets(file: &File, ambiguous: &BTreeSet<Span>, sink: &mut Sink) {
    let items = Posts::new(file, ambiguous);
    let (_, out) = ask(
        k::ct_calls_posts,
        &items.x.p,
        items.x.a.as_bytes(),
        "",
        "",
        &[],
    );
    let mut rest = &out[..];
    while !rest.is_empty() {
        let code = u32::from_le_bytes(rest[..4].try_into().unwrap());
        let n = u32::from_le_bytes(rest[4..8].try_into().unwrap()) as usize;
        let id = ["type-game-message", "type-post-message"][(code as usize >> 1) & 1];
        let span = items.site(code);
        let message = std::str::from_utf8(&rest[8..8 + n]).unwrap().to_owned();
        sink.push(TypeError { id, span, message });
        rest = &rest[8 + n..]
    }
}
