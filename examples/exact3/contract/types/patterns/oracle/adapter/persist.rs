use crate::{
    pa::{ask, k, text},
    pa_input::{persist, settings},
    Sink, Ty, TypeError, Types,
};
use contract_syntax::{Expanded, File};
fn refusal(state: &str, t: &Ty) -> Option<String> {
    let (p, b, c) = persist(t);
    let (op, msg) = text(k::ct_patterns_persist, &p, state, &b, &c, "");
    (op != 0).then_some(msg)
}
pub(crate) fn check(file: &File, types: &Types, expanded: &Expanded, sink: &mut Sink) {
    let x = settings(file, types, expanded);
    let children = file
        .components
        .iter()
        .skip(1)
        .flat_map(|child| child.persist.iter().map(move |p| (child, p)))
        .collect::<Vec<_>>();
    let (_, plan) = ask(k::ct_patterns_persist, &x.p, x.a.as_bytes(), "", "", &[]);
    let mut steps = plan
        .chunks_exact(4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize);
    while let Some(j) = steps.next() {
        if let Some(&(c, p)) = children.get(j) {
            let (_, message) = text(
                k::ct_patterns_persist,
                &[1],
                &file.components[0].name,
                &c.name,
                &p.name,
                "",
            );
            sink.push(TypeError {
                id: "type-persist-child",
                message,
                span: p.span,
            })
        } else {
            let p = &expanded.root.persist[j - children.len()];
            let slot = &types.components[0].slots[steps.next().unwrap()];
            if let Some(message) = refusal(&p.name, slot) {
                sink.push(TypeError {
                    id: "type-persist-type",
                    message,
                    span: p.span,
                })
            }
        }
    }
}
