use crate::attribute_projection::Stream;
fn route_policy(
    row: &contract_syntax::RouteDecl,
) -> Result<
    (
        exact_plan::RenderPolicy,
        exact_plan::ActivatePolicy,
        exact_plan::PaintPolicy,
    ),
    LowerError,
> {
    use exact_plan::{ActivatePolicy as A, PaintPolicy as P, RenderPolicy as R};
    let fields = crate::attribute_projection::policy_stream(&row.fields);
    let mut dst = vec![0; fields.data.len() + row.name.len() + 512];
    let mut policy = [0; 3];
    let r = cl_ffi::cl_declare_routes(
        row.name.as_bytes(),
        row.pattern.as_bytes(),
        &fields.data,
        &mut policy,
        &mut dst,
    )
    .unwrap();
    if r != 0 {
        let at = (r >> 32) as u32;
        let span = if at == u32::MAX {
            row.span
        } else {
            row.fields[fields.offsets.binary_search(&at).unwrap()].span
        };
        return Err(crate::attribute_projection::error(
            &dst[..r as u32 as usize],
            span,
        ));
    }
    Ok((
        [R::Client, R::Build, R::Cached, R::Request][policy[0] as usize],
        [A::Inferred, A::Idle, A::Never, A::Interaction][policy[1] as usize],
        [P::Settled, P::Boot][policy[2] as usize],
    ))
}
pub(crate) fn split_placeholder(attrs: &[Attr]) -> Option<&Attr> {
    let s = Stream::attrs(attrs);
    let index = cl_ffi::cl_split_placeholder(&s.data).unwrap();
    s.offsets.binary_search(&index).ok().map(|i| &attrs[i])
}
pub(super) fn matches_id(value: &Expr, name: &str) -> Option<bool> {
    let s = crate::attribute_projection::leaves(value);
    match cl_ffi::cl_matches_id(&s, name.as_bytes()).unwrap() {
        0 => Some(false),
        1 => Some(true),
        2 => None,
        _ => panic!("invalid id projection"),
    }
}
impl NavPlace {
    fn number(&self) -> u32 {
        match self {
            Self::Outside => 0,
            Self::RootChild(..) => 1,
            Self::TabbedRootChild(..) => 2,
            Self::PanelChild(..) => 3,
            Self::InRoot(..) => 4,
            Self::InRoute(..) => 5,
        }
    }
    pub(crate) fn is_route(&self, attrs: &[Attr]) -> bool {
        cl_ffi::cl_routes_is_route(self.number(), &Stream::attrs(attrs).data).unwrap()
    }
    pub(crate) fn primary_scroll(&self, attrs: &[Attr]) -> bool {
        let name = match self {
            Self::InRoute(s) => s.as_deref(),
            _ => None,
        };
        cl_ffi::cl_routes_primary_scroll(
            self.number(),
            name.is_some(),
            name.unwrap_or("").as_bytes(),
            &Stream::attrs(attrs).data,
        )
        .unwrap()
    }
    pub(crate) fn unnamed(&self, first: bool, attrs: &[Attr], span: Span) -> Option<Vec<Attr>> {
        cl_ffi::cl_routes_unnamed(self.number(), first, &Stream::attrs(attrs).data)
            .unwrap()
            .then(|| {
                let mut rows = attrs.to_vec();
                rows.push(Attr {
                    name: "navigationBack".into(),
                    value: Expr::Str(String::new(), span),
                    span,
                    written: crate::IMPLIED,
                });
                rows
            })
    }
    pub(crate) fn sheet_page(&self, attrs: &[Attr], span: Span) -> Option<Vec<Attr>> {
        cl_ffi::cl_routes_sheet_page(self.number(), &Stream::attrs(attrs).data)
            .unwrap()
            .then(|| {
                let mut rows = attrs.to_vec();
                rows.insert(
                    0,
                    Attr {
                        name: "background-color".into(),
                        value: Expr::Str("-exact-background".into(), span),
                        span,
                        written: crate::IMPLIED,
                    },
                );
                rows
            })
    }
}

fn linked_tabs(children: &[Node]) -> (Vec<Expr>, bool) {
    let (tree, fields, values) = crate::attribute_projection::tab_input(children);
    let mut links = vec![0; 2 * (tree.len() / 3)];
    let mut chosen = vec![0; values.len()];
    loop {
        let r =
            cl_ffi::cl_routes_linked_tabs(&tree, &fields.data, &mut links, &mut chosen).unwrap();
        assert_ne!(r, u64::MAX);
        let count = usize::try_from(r & u64::from(u32::MAX)).unwrap();
        if count > chosen.len() {
            chosen.resize(count, 0);
            continue;
        }
        return (
            chosen[..count]
                .iter()
                .map(|p| values[fields.offsets.binary_search(p).unwrap()].clone())
                .collect(),
            r >> 32 != 0,
        );
    }
}

pub(crate) fn attribute_guard_names(file:&File, condition:&Expr)->Vec<u8> {
    let (d,kinds,id)=contract_syntax::attribute_document::borrow(file,condition);
    let mut size=1024;
    loop {
        let mut dst=vec![0;size];
        let n=cl_ffi::cl_routes_guard_names(1,id,&d.rows,&d.cells,&d.ranges,&kinds,
            &d.edges,&d.bytes,&mut vec![0;size],&mut dst).unwrap();
        assert_ne!(n,u32::MAX,"invalid guard document");
        if n!=u32::MAX-1 {
            assert!(n as usize<=dst.len());
            dst.truncate(n as usize);
            return dst;
        }
        size=size.checked_mul(2).filter(|&n|n<u32::MAX as usize).expect("guard document too large");
    }
}
