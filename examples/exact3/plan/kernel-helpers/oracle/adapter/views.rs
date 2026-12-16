use crate::{
    head::HeadNode,
    pack::{Wire, word},
};
use exact_kernel_style::{PropId as P, PropValue};

pub fn begin(roots: &[u32]) -> Wire {
    let mut w = Wire::default();
    w.words(&[word(roots.len())]);
    w.words(roots);
    w
}
// Sizes and text offsets count from the reply's start, so a host can
// pass K any run of replies.
fn finish(w: &mut Wire, a: usize) {
    let size = word(w.0.len() - a);
    w.0[a + 8..a + 12].copy_from_slice(&size.to_le_bytes());
}
pub fn reply(w: &mut Wire, kind: u32, id: u32, value: Option<u32>) {
    let a = w.0.len();
    w.words(&[kind, id, 0, value.is_some().into(), value.unwrap_or(0)]);
    finish(w, a)
}
pub fn node(w: &mut Wire, id: u32, n: Option<&HeadNode<'_>>) {
    let Some((ty, p, kids)) = n else {
        return reply(w, 1, id, None);
    };
    let a = w.0.len();
    w.words(&[1, id, 0, 1, *ty as u32]);
    let (has, status) = match p.get(P::HeadStatus) {
        Some(PropValue::Int(code)) => (1, *code as u64),
        _ => (0, 0),
    };
    let edited = match p.get(P::HeadEdited) {
        Some(PropValue::Bool(b)) => 1 + *b as u32,
        _ => 0,
    };
    let children: Vec<_> = kids.iter().collect();
    w.words(&[
        0,
        0,
        0,
        0,
        0,
        has,
        status as u32,
        (status >> 32) as u32,
        edited,
        0,
        0,
        0,
        0,
        0,
        word(children.len()),
    ]);
    w.words(&children);
    w.blob(
        p.str(P::NavigationPresentation)
            .unwrap_or_default()
            .as_bytes(),
    );
    for (i, key) in [
        (5, P::HeadTitle),
        (6, P::HeadDescription),
        (7, P::HeadImage),
        (8, P::HeadCanonical),
        (9, P::HeadRobots),
        (14, P::NavigationKey),
        (15, P::NavigationBack),
        (16, P::AccessibilityRole),
        (17, P::Id),
        (18, P::AccessibilityControls),
    ] {
        if let Some(t) = p.str(key) {
            let address = w.blob(t.as_bytes()) - word(a);
            w.0[a + 4 * i..a + 4 * i + 4].copy_from_slice(&address.to_le_bytes());
        }
    }
    finish(w, a)
}
