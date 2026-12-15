// The producer lends the complete type tree, including ordered enum
// names and action arities. No object address or Rust equality enters
// the projection. Occurrences are resolved by the K catalog.
fn type_ids<'a>(types: impl Iterator<Item = &'a [Ty]>) -> Vec<u32> {
    use contract_syntax::IdCarrier;
    let mut names = crate::components::Occurrences::default();
    let mut positions = vec![];
    let mut tokens = vec![];
    let mut ends = vec![];
    for row in types {
        let mut stack: Vec<_> = row.iter().rev().collect();
        while let Some(t) = stack.pop() {
            match t {
                Ty::Enum(items) => {
                    tokens.extend([0, items.len() as u32]);
                    for item in items {
                        positions.push(tokens.len());
                        tokens.push(names.add(item.as_bytes()));
                    }
                }
                Ty::Id(s, carrier) => {
                    tokens.extend([
                        1,
                        match carrier {
                            IdCarrier::String => 0,
                            IdCarrier::Number => 1,
                        },
                    ]);
                    positions.push(tokens.len());
                    tokens.push(names.add(s.as_bytes()));
                }
                Ty::TaggedEnum(s) | Ty::Record(s) => {
                    tokens.push(if matches!(t, Ty::TaggedEnum(_)) {
                        2
                    } else {
                        10
                    });
                    positions.push(tokens.len());
                    tokens.push(names.add(s.as_bytes()));
                }
                Ty::Number => tokens.push(3),
                Ty::String => tokens.push(4),
                Ty::Bool => tokens.push(5),
                Ty::Unit => tokens.push(6),
                Ty::Option(v) => {
                    tokens.push(7);
                    stack.push(v);
                }
                Ty::List(v) => {
                    tokens.push(8);
                    stack.push(v);
                }
                Ty::BoundedList(v, n) => {
                    tokens.extend([9, *n]);
                    stack.push(v);
                }
                Ty::Action(None) => tokens.push(11),
                Ty::Action(Some(args)) => {
                    tokens.extend([12, args.len() as u32]);
                    stack.extend(args.iter().rev());
                }
                Ty::Unknown => tokens.push(13),
            }
        }
        ends.push(u32::try_from(tokens.len()).unwrap());
    }
    for (pos, id) in positions.into_iter().zip(names.resolve(false).0) {
        tokens[pos] = id;
    }
    let mut ids = vec![0; ends.len()];
    assert_eq!(
        cl_ffi::ffi::cl_components_type_ids(&tokens, &ends, &mut ids).unwrap(),
        0
    );
    ids
}
