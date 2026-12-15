use crate::ck::{k, text};
use crate::ck_input as input;

pub(super) fn can_unify(a: &Ty, b: &Ty) -> bool {
    let q = input::pair(a, b);
    k::ct_checks_accept(&q.words, q.pool.as_bytes(), &[], &[], &[], &mut [], &mut []).unwrap() != 0
}
pub(super) fn roster_accepts(f: exact_plan::Stdlib, spec: &str, t: &Ty) -> bool {
    let q = input::roster(f, Some(t));
    k::ct_checks_roster(
        &q.words,
        spec.as_bytes(),
        q.pool.as_bytes(),
        &[],
        &[],
        &mut [],
        &mut [],
    )
    .unwrap()
        != 0
}
pub(super) fn roster_spelling(f: exact_plan::Stdlib, spec: &str) -> &str {
    // Each roster discriminant has at most one alternate spelling.
    static INTERN: [std::sync::OnceLock<String>; 7] = [const { std::sync::OnceLock::new() }; 7];
    let q = input::roster(f, None);
    let (_, s) = text(k::ct_checks_roster, &q.words, spec, "", "", "");
    if s == spec {
        return spec;
    }
    INTERN[q.words[0] as usize].get_or_init(|| s)
}
pub(super) fn call_arity<P: std::fmt::Display>(
    name: &str,
    given: usize,
    params: impl IntoIterator<Item = P>,
) -> String {
    let q = input::strings(
        &[given as u32, ((given as u64) >> 32) as u32],
        params.into_iter().map(|p| p.to_string()),
    );
    text(k::ct_checks_arity, &q.words, name, &q.pool, "", "").1
}
pub(super) fn unknown_props(component: &Component, args: &[Attr], span: Span) -> TypeError {
    let q = input::strings(
        &[2, component.props.len() as u32],
        component
            .props
            .iter()
            .map(|p| &p.name)
            .chain(args.iter().map(|a| &a.name)),
    );
    TypeError {
        id: "type-unknown-prop",
        span,
        message: text(
            k::ct_checks_unknown,
            &q.words,
            &component.name,
            &q.pool,
            "",
            "",
        )
        .1,
    }
}
impl Shapes {
    pub(super) fn unknown_type(&self, name: &str, span: Span) -> TypeError {
        let q = input::strings(&[0], self.map.keys());
        TypeError {
            id: "type-unknown",
            span,
            message: text(k::ct_checks_unknown, &q.words, name, &q.pool, "", "").1,
        }
    }
    pub(super) fn unknown_field(&self, shape: &str, field: &str, span: Span) -> TypeError {
        let q = input::strings(
            &[1],
            self.map.get(shape).into_iter().flatten().map(|(n, _)| n),
        );
        TypeError {
            id: "type-unknown-field",
            span,
            message: text(k::ct_checks_unknown, &q.words, field, &q.pool, shape, "").1,
        }
    }
}
pub(crate) fn option_field_error(
    opt_ty: &Ty,
    inner: &Ty,
    field: &str,
    shapes: &Shapes,
    span: Span,
) -> TypeError {
    let q = input::field(inner, shapes);
    TypeError {
        id: "type-not-a-record",
        span,
        message: text(
            k::ct_checks_option,
            &q.words,
            &opt_ty.to_string(),
            field,
            &q.pool,
            "",
        )
        .1,
    }
}
pub(crate) fn option_compare_error(a: &Ty, b: &Ty, span: Span) -> TypeError {
    let q = input::compare(a, b);
    TypeError {
        id: "type-operand",
        span,
        message: text(
            k::ct_checks_option,
            &q.words,
            &a.to_string(),
            &b.to_string(),
            &q.pool,
            "",
        )
        .1,
    }
}
