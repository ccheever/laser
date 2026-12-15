use crate::ca::{ask, k, text};
use crate::ca_input::{self as input, Tape};
pub(super) fn capture_count(action: &Action) -> usize {
    let x = Tape::captures(std::slice::from_ref(action), 0);
    text(k::ct_calls_captures, &x.p, &x.a, "", "", "").0 as usize
}
pub(super) fn captures(c: &Component) -> Option<std::sync::Arc<[usize]>> {
    let x = Tape::captures(&c.actions, 1);
    let (code, out) = ask(k::ct_calls_captures, &x.p, x.a.as_bytes(), "", "", &[]);
    (code != 0).then(|| {
        out.chunks_exact(4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize)
            .collect()
    })
}
impl Scope {
    pub(super) fn action_captures(&self, target: Ref) -> usize {
        text(
            k::ct_calls_captures,
            &input::capture_target(target, self),
            "",
            "",
            "",
            "",
        )
        .0 as usize
    }
}
fn different_scalar_kinds(a: &Ty, b: &Ty) -> bool {
    text(k::ct_calls_conflict, &input::conflict(a, b), "", "", "", "").0 != 0
}
pub(super) fn unquoted_token(op: UnOp, inner: &Expr, sc: &Scope, minus: Span) -> Option<TypeError> {
    let x = Tape::token(op == UnOp::Neg, inner, minus, sc);
    let n = match inner {
        Expr::Ident(n, _) => n.as_str(),
        _ => "",
    };
    let (code, message) = text(k::ct_calls_token, &x.p, n, &x.a, "", "");
    let at = inner.span();
    let span = match code {
        0 => return None,
        1 => at,
        2 => Span::at(minus.line, minus.col, at.end_col, minus.source_id),
        _ => unreachable!(),
    };
    Some(TypeError {
        id: "type-unknown-name",
        span,
        message,
    })
}
pub(super) fn unknown_function(name: &str, sc: &Scope, sh: &Shapes, span: Span) -> TypeError {
    let x = Tape::unknown(sc, sh);
    let (code, message) = text(k::ct_calls_unknown, &x.p, name, &x.a, "", "");
    TypeError {
        id: [
            "",
            "type-now-renamed",
            "type-refused-idiom",
            "type-unknown-function",
        ][code as usize],
        span,
        message,
    }
}
