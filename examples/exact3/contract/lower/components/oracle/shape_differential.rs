#[test]
fn component_shape_differential() {
    use contract_syntax::IdCarrier;
    use contract_types::Ty;
    let variants = vec![
        Ty::Id("User".into(), IdCarrier::Number),
        Ty::Id("User".into(), IdCarrier::String),
        Ty::Id("Post".into(), IdCarrier::String),
        Ty::Record("Post".into()),
        Ty::TaggedEnum("Post".into()),
        Ty::Enum(vec!["hot".into(), "cold".into()]),
        Ty::Enum(vec!["cold".into(), "hot".into()]),
        Ty::Action(None),
        Ty::Action(Some(vec![])),
        Ty::Action(Some(vec![Ty::Number, Ty::Bool])),
        Ty::Action(Some(vec![Ty::Bool, Ty::Number])),
        Ty::Option(Box::new(Ty::List(Box::new(Ty::Unknown)))),
        Ty::BoundedList(Box::new(Ty::Number), 1),
        Ty::BoundedList(Box::new(Ty::Number), 2),
    ];
    let mut signatures = vec![vec![]];
    for ty in variants {
        signatures.push(vec![ty.clone()]);
        signatures.push(vec![Ty::String, ty.clone()]);
        signatures.push(vec![ty]);
    }
    signatures.push(vec![]);
    let ids = type_ids(signatures.iter().map(Vec::as_slice));
    for (i, s) in signatures.iter().enumerate() {
        assert_eq!(
            ids[i] as usize,
            signatures.iter().position(|t| t == s).unwrap()
        );
        for (j, t) in signatures.iter().enumerate() {
            let full = [
                0,
                1,
                0,
                ids[i],
                s.len() as u32,
                0,
                1,
                0,
                ids[j],
                t.len() as u32,
            ];
            let mut out = [u32::MAX];
            let status =
                cl_ffi::ffi::cl_components_project(&full, &full[..5], &[0], &mut out).unwrap();
            assert_eq!(status, if s == t { 3 } else { 1 });
            if s == t {
                assert_eq!(out[0], 0);
            }
        }
    }
}
