// Only operand-local declarations cross the boundary. Ancestor
// selection and shadowing belong to the occurrence arena.
fn project_visit<'a>(
    root: &'a Expr,
    initial: &[&'a str],
    lend: &mut impl FnMut(&'a str) -> u32,
    events: &mut Vec<u32>,
    binds: &mut Vec<u32>,
) -> u32 {
    let mut stack = vec![(root, 0, initial.to_vec())];
    let mut references = 0;
    while let Some((e, depth, edge)) = stack.pop() {
        binds.extend(edge.into_iter().map(&mut *lend));
        let (role, name) = match e {
            Expr::Ident(n, _) => (1, lend(n)),
            Expr::Call(n, _, _) => (2, lend(n)),
            _ => (0, 0),
        };
        events.extend([depth, role, name, binds.len() as u32]);
        references += u32::from(role != 0);
        for (child, decl) in e.scoped_operands() {
            stack.push((child, depth + 1, decl.iter().collect()));
        }
    }
    references
}

fn resolve_visits(
    mut events: Vec<u32>,
    mut binds: Vec<u32>,
    ids: &[u32],
    derives: bool,
) -> Vec<u32> {
    for row in events.chunks_exact_mut(4) {
        if row[1] != 0 {
            row[2] = ids[row[2] as usize];
        }
    }
    for name in &mut binds {
        *name = ids[*name as usize];
    }
    let mut refs = vec![0; 3 * (events.len() / 4)];
    let n = cl_ffi::ffi::cl_components_visits(0, &events, &binds, derives, &mut refs).unwrap();
    assert_ne!(n, u32::MAX);
    refs.truncate(3 * n as usize);
    refs
}

fn expr_reads<'a>(value: &'a Expr, names: &mut BTreeSet<&'a str>, bound: &mut Vec<&'a str>) {
    let mut book = Occurrences::default();
    let mut loans = Vec::new();
    let mut lend = |s: &'a str| {
        loans.push(s);
        book.add(s.as_bytes())
    };
    let (mut events, mut binds) = (vec![], vec![]);
    project_visit(value, bound, &mut lend, &mut events, &mut binds);
    let (ids, reps) = book.resolve(false);
    let refs = resolve_visits(events, binds, &ids, false);
    let mut mask = vec![0; reps.len()];
    assert_eq!(
        cl_ffi::ffi::cl_components_view_reads(&refs, &[], &mut mask).unwrap(),
        0
    );
    names.extend(
        reps.into_iter()
            .zip(mask)
            .filter_map(|(i, m)| (m != 0).then_some(loans[i as usize])),
    );
}
