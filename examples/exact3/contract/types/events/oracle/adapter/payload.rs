use crate::{
    ev::{ask, k, TERMS},
    Ty,
};
use contract_syntax::Expr;
#[path = "message_input.rs"]
mod input;

/// Whether a DOM attribute with this syntax is a handler.
pub fn is_handler(name: &str, value: &Expr) -> bool {
    let form = matches!(value, Expr::Ident(..) | Expr::Call(..)) as u32;
    ask(k::ct_ev_handler, &[0, form], name, "", "", "").0 == 1
}
/// Default payload type selected by the event roster.
pub fn handler_payload(attr: &str) -> Option<&'static str> {
    let id = ask(k::ct_ev_handler, &[1, 0], attr, "", "", "").0;
    (id != 0).then(|| TERMS[id as usize])
}
/// Inclusive arity range including any event record.
pub fn handler_arity(attr: &str, given: usize) -> Option<std::ops::RangeInclusive<usize>> {
    let p = [2, given as u32, ((given as u64) >> 32) as u32, 0, 0];
    let mut out = [0; 16];
    let word = k::ct_ev_handler(&p, attr.as_bytes(), b"", b"", b"", &mut out).unwrap();
    if word == 0 {
        return None;
    }
    assert_eq!(word, 0x100000010);
    let number = |at: usize| u64::from_le_bytes(out[at..at + 8].try_into().unwrap()) as usize;
    Some(number(0)..=number(8))
}
/// Check the parameter count and final event record.
pub fn handler_accepts(attr: &str, given: usize, params: &[Ty]) -> bool {
    let (tag, record) = match params.last() {
        Some(Ty::Unknown) => (12, ""),
        Some(Ty::Record(n)) => (10, n.as_str()),
        _ => (0, ""),
    };
    let p = [
        3,
        given as u32,
        ((given as u64) >> 32) as u32,
        params.len().try_into().unwrap(),
        tag,
    ];
    ask(k::ct_ev_handler, &p, attr, "", record, "").0 == 1
}
/// Ordered payload fields for the selected control.
pub fn handler_parameters(event: &str, control: Option<&str>) -> Vec<(&'static str, &'static str)> {
    let mut fields = vec![];
    for i in 0.. {
        let pair = ask(
            k::ct_ev_handler,
            &[4, i],
            event,
            control.unwrap_or(""),
            "",
            "",
        )
        .0;
        if pair == 0 {
            break;
        }
        fields.push((TERMS[(pair & 65535) as usize], TERMS[(pair >> 16) as usize]));
    }
    fields
}
/// Describe the valid action declaration at the current site.
pub fn handler_arity_message(
    event: &str,
    control: Option<&str>,
    name: &str,
    args: &[Expr],
    params: &[(String, Ty)],
    arg_types: &[Option<Ty>],
) -> String {
    let (p, pool) = input::pack(args, params, arg_types);
    ask(
        k::ct_ev_message,
        &p,
        event,
        control.unwrap_or(""),
        name,
        &pool,
    )
    .1
}
/// Render the control-independent handler signature.
pub fn handler_signature(event: &str) -> Option<String> {
    let (code, message) = ask(k::ct_ev_handler, &[5, 0], event, "", "", "");
    (code == 1).then_some(message)
}
