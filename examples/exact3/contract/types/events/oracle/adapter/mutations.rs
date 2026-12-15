use crate::{
    ev::{ask, k, resource_input as input},
    Sink, TypeError,
};
use contract_syntax::{Component, MutationDecl};
pub(crate) fn check(c: &Component, m: &MutationDecl, sink: &mut Sink) {
    let (mut p, pool) = input::mutation(c, m);
    // There is one slot per refresh, one for then and a final end marker.
    for i in 0..=m.refreshes.len() + 1 {
        p[3] = i.try_into().unwrap();
        let (code, message) = ask(k::ct_ev_mutation, &p, &m.name, &pool, "", "");
        let id = match code {
            0 => continue,
            1 => "type-parallel-then",
            2 => "type-refreshes-not-resource",
            3 => "type-refreshes-duplicate",
            4 => return,
            _ => unreachable!(),
        };
        let span = if i == 0 {
            m.then.as_ref().unwrap().1
        } else {
            m.refreshes[i - 1].1
        };
        sink.push(TypeError { id, message, span });
    }
    unreachable!("missing end marker for mutation checks")
}
