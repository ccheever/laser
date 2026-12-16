// The checked producer lends constructors in postorder. K assigns
// canonical IDs and reports completeness and action arity policy.
pub(crate) fn checked_values<'a>(
    values: impl IntoIterator<Item = &'a contract_types::Ty>,
) -> (Vec<[u32; 2]>, Vec<u32>) {
    let (shapes, types) = checked_shapes(values, None);
    (
        shapes.chunks_exact(3).map(|v| [v[1], v[2]]).collect(),
        types,
    )
}

pub(crate) fn checked_shapes<'a>(
    values: impl IntoIterator<Item = &'a contract_types::Ty>,
    ends: Option<&[u32]>,
) -> (Vec<u32>, Vec<u32>) {
    use contract_syntax::IdCarrier;
    use contract_types::Ty;
    #[derive(Default)]
    struct Input {
        names: Occurrences,
        rows: Vec<u32>,
        items: Vec<u32>,
        row_names: Vec<usize>,
        item_names: Vec<usize>,
    }
    impl Input {
        fn add(&mut self, t: &Ty) -> u32 {
            let (tag, first, aux) = match t {
                Ty::Enum(members) => {
                    for m in members {
                        self.item_names.push(self.items.len());
                        self.items.push(self.names.add(m.as_bytes()));
                    }
                    (0, 0, 0)
                }
                Ty::Id(s, carrier) => {
                    self.row_names.push(self.rows.len() + 1);
                    (
                        1,
                        self.names.add(s.as_bytes()),
                        u32::from(matches!(carrier, IdCarrier::Number)),
                    )
                }
                Ty::TaggedEnum(s) | Ty::Record(s) => {
                    self.row_names.push(self.rows.len() + 1);
                    (
                        if matches!(t, Ty::Record(_)) { 10 } else { 2 },
                        self.names.add(s.as_bytes()),
                        0,
                    )
                }
                Ty::Number => (3, 0, 0),
                Ty::String => (4, 0, 0),
                Ty::Bool => (5, 0, 0),
                Ty::Unit => (6, 0, 0),
                Ty::Option(x) => (7, self.add(x), 0),
                Ty::List(x) => (8, self.add(x), 0),
                Ty::BoundedList(x, n) => (9, self.add(x), *n),
                Ty::Action(None) => (11, u32::MAX, 0),
                Ty::Action(Some(args)) => {
                    let members: Vec<_> = args.iter().map(|v| self.add(v)).collect();
                    self.items.extend(members);
                    (11, 0, 0)
                }
                Ty::Unknown => (12, 0, 0),
            };
            let id = self.rows.len() / 4;
            self.rows.extend([tag, first, aux, self.items.len() as u32]);
            id as u32
        }
    }
    let mut v = Input::default();
    let roots: Vec<_> = values.into_iter().map(|t| v.add(t)).collect();
    let names = v.names.resolve(false).0;
    for pos in v.row_names {
        v.rows[pos] = names[v.rows[pos] as usize];
    }
    for pos in v.item_names {
        v.items[pos] = names[v.items[pos] as usize];
    }
    let mut edges = vec![0; v.items.len()];
    let mut types = vec![0; v.rows.len() + 3];
    let mut results = vec![0; v.rows.len() / 2];
    assert_eq!(
        cl_ffi::ffi::cl_components_type_table(
            1,
            &v.rows,
            &mut v.items,
            &mut types,
            &mut edges,
            &mut results
        )
        .unwrap(),
        0
    );
    let single;
    let ends = match ends {
        Some(input) => input,
        None => {
            single = (1..=roots.len() as u32).collect::<Vec<_>>();
            &single
        }
    };
    let mut out = vec![0; 3 * ends.len()];
    assert_eq!(
        cl_ffi::ffi::cl_components_shapes(
            1,
            &types,
            &results,
            &roots,
            ends,
            &mut vec![0; roots.len()],
            &mut vec![0; ends.len()],
            &mut out
        )
        .unwrap(),
        0
    );
    (out, types)
}

// Keep original spans in the host loan. The private extent of a
// Rust Span is unavailable to external crates. Each span has its
// own syntax row even when coordinates agree.
pub(crate) fn document_value(value: &Expr, attr: Option<&Attr>) -> Option<(u32, [u32; 8])> {
    let (tag, text, bits) = match value {
        Expr::Number(x, _) => (0, "", x.to_bits()),
        Expr::Str(s, _) => (1, s.as_str(), 1),
        Expr::Bool(b, _) => (3, "", u64::from(*b)),
        Expr::Ident(n, _) => (7, n.as_str(), 1),
        _ => return None,
    };
    let key = attr.map_or("", |a| a.name.as_str());
    let mut rows = vec![2, 0, 0, 5, 58, tag, 5, 7];
    let span = |s: Span| {
        [
            s.line as u64,
            s.col as u64,
            s.end_col as u64,
            s.source_id as u64,
            0,
        ]
    };
    let mut cells = span(value.span()).to_vec();
    cells.extend([bits, 0]);
    let item = if let Some(a) = attr {
        rows.extend([2, 0, 7, 12, 55, 0, 12, 16]);
        cells.extend(span(a.span));
        cells.extend([0, 1, 2, u64::from(a.written)]);
        3
    } else {
        1
    };
    let bytes = [key.as_bytes(), text.as_bytes()].concat();
    let ranges = [0, key.len() as u32, key.len() as u32, bytes.len() as u32];
    let mut dst = [0; 8];
    let flags = cl_ffi::ffi::cl_components_document(
        1,
        u32::MAX,
        item,
        &rows,
        &cells,
        &ranges,
        &[0; 2],
        &[],
        &bytes,
        contract_syntax::EXACT_RM_RESOURCE.as_bytes(),
        &mut vec![0; text.len()],
        &mut dst,
    )
    .unwrap();
    assert_ne!(flags, u32::MAX);
    Some((flags, dst))
}
