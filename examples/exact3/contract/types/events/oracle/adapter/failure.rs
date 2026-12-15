use crate::{
    ev::{ask, k, reference},
    pages, Scope, Shapes, Ty, TypeError,
};
use contract_syntax::{Expr, Span};
impl Scope {
    /// Resolve the identity of an authored status operand.
    pub fn status_ref(&self, name: &str, span: Span, s: &Shapes) -> Option<StatusRef> {
        let (kind, index) = reference(self, name);
        match ask(
            k::ct_ev_status,
            &[0, kind, (!self.component().is_empty()) as u32],
            "",
            "",
            "",
            "",
        )
        .0
        {
            0 => None,
            1 => Some(StatusRef::Resource(index)),
            2 => Some(StatusRef::Mutation(index)),
            3 => s.collections.as_ref()?.status(name, span),
            _ => unreachable!(),
        }
    }
}
pub(super) fn declare(s: &mut Shapes) {
    crate::ev::declare(4, s)
}
pub(super) fn check(
    name: &str,
    args: &[Expr],
    span: Span,
    scope: &Scope,
    shapes: &Shapes,
) -> Option<Result<Ty, TypeError>> {
    let (ident, target, at) = match args {
        [Expr::Ident(n, s)] => (1, n.as_str(), *s),
        _ => (0, "", span),
    };
    let mut p = [1, ident, u32::MAX, u32::MAX];
    loop {
        let (code, message) = ask(k::ct_ev_status, &p, name, target, "", "");
        match code {
            0 => return None,
            6 => {
                p[2] = match scope.status_ref(target, at, shapes) {
                    None => 0,
                    Some(StatusRef::Resource(_)) => 1,
                    Some(StatusRef::Mutation(_)) => 2,
                    Some(StatusRef::Collection(_)) => 3,
                    Some(StatusRef::Write(_)) => 4,
                }
            }
            7 => return Some(Ok(Ty::Bool)),
            8 => return Some(Ok(Ty::Option(Box::new(Ty::Record("Failure".into()))))),
            9 => {
                p[3] = (scope.lookup(target).is_none()
                    && shapes
                        .collections
                        .as_ref()
                        .is_some_and(|c| c.foreign_result(scope.component(), target, at)))
                    as u32
            }
            129..=133 => {
                return Some(pages::check_status(
                    pages::opcode(code - 128).unwrap(),
                    name,
                    args,
                    span,
                    scope,
                ))
            }
            _ => {
                let id = match code >> 4 {
                    1 => "type-pending-argument",
                    2 => "type-current-argument",
                    3 => "type-failed-argument",
                    4 => "type-failure-argument",
                    _ => unreachable!(),
                };
                return Some(Err(TypeError {
                    id,
                    message,
                    span: if code & 15 == 1 { span } else { at },
                }));
            }
        }
    }
}
