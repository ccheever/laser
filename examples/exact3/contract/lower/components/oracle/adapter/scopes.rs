// Scope exposes lookup, region_depth and no binding iterator. Lend
// one terminal binding per spelling. K projects the directories for
// both scopes, walks operand binders and resolves each occurrence.
fn read_events(e: &Expr, reader: &Scope, owner: &Scope) -> Vec<u32> {
    use contract_types::Ref;
    fn collect<'a>(e: &'a Expr, words: &mut Vec<&'a str>, events: &mut Vec<u32>) {
        if let Expr::Ident(n, _) = e {
            events.extend([0, words.len() as u32, 0]);
            words.push(n);
        }
        for (child, binds) in e.scoped_operands() {
            for n in binds.iter() {
                events.extend([1, words.len() as u32, 0]);
                words.push(n);
            }
            collect(child, words, events);
            for _ in binds.iter() {
                events.extend([2, 0, 0]);
            }
        }
    }
    let (mut words, mut events) = (Vec::new(), Vec::new());
    collect(e, &mut words, &mut events);
    let mut book = crate::components::Occurrences::default();
    for word in &words {
        book.add(word.as_bytes());
    }
    let (ids, reps) = book.resolve(false);
    for row in events.chunks_exact_mut(3) {
        if row[0] != 2 {
            row[1] = ids[row[1] as usize];
        }
    }
    let mut out = vec![0; events.len() * 2];
    for (i, scope) in [reader, owner].iter().enumerate() {
        let unknown = Ty::Unknown;
        let mut types = vec![&unknown];
        let mut visible = Vec::new();
        for &word in &reps {
            let Some((binding, ty)) = scope.lookup(words[word as usize]) else {
                visible.extend([0, 0, 0]);
                continue;
            };
            let (tag, index) = match binding {
                Ref::Slot(x) => (1, x),
                Ref::Derive(x) => (2, x),
                Ref::Resource(x) => (3, x),
                Ref::Mutation(x) => (4, x),
                Ref::Action(x) => (5, x),
                Ref::Prop(x) => (6, x),
                Ref::Param(x) => (7, x),
                Ref::Item(x) => (8, x),
                Ref::Index(x) => (9, x),
                Ref::Bound(x) => (10, x),
                Ref::Local(x) => (11, x),
            };
            visible.extend([tag, index, types.len() as u32]);
            types.push(ty);
        }
        let facts = crate::components::checked_values(types).0;
        for row in visible.chunks_exact_mut(3) {
            row[2] = facts[row[2] as usize][0];
        }
        let depth = scope.region_depth();
        let n = cl_ffi::ffi::cl_sharing_scope(
            1,
            depth,
            i == 1,
            &visible,
            &events,
            &mut vec![0; 11 + 4 * (depth as usize + events.len() / 3)],
            &mut vec![0; 4 * (reps.len() + events.len() / 3)],
            &mut out,
        )
        .unwrap();
        assert_ne!(n, u32::MAX);
        if i == 1 {
            assert_eq!(out.len(), 6 * n as usize);
        }
        out.truncate(6 * n as usize);
    }
    out
}
