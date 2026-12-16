// The syntax projection is visited twice. Only occurrence and scope IDs
// survive between admission and applying the ordered callback stream.
#[derive(Default)]
struct ParamVisits {
    tree: Vec<u32>,
    edits: Vec<u32>,
    flags: Vec<u32>,
    ids: Vec<u32>,
    cursor: usize,
}
impl ParamVisits {
    fn node(&mut self, parent: u32, scope: u32, edge: u32) -> u32 {
        let id = u32::try_from(self.tree.len() / 3).unwrap();
        self.tree.extend([parent, scope, edge]);
        id
    }
    fn check(&mut self) {
        (self.flags, self.ids) = occurrence_ids(&self.tree, &self.edits);
    }
    fn leaf(&mut self, id: u32, scope: u32, text: &mut String, mut at: At, f: &mut Visit<'_>) {
        if self.flags.is_empty() {
            self.edits.extend([id, scope]);
        } else {
            let item = self.ids[self.cursor];
            self.cursor += 1;
            assert_eq!(item, id);
            let flags = self.flags[item as usize];
            at.value = flags & 1 != 0;
            at.quoted = flags & 2 != 0;
            f(text, at);
        }
    }
}
fn texts(e: &mut Expr, value: bool, f: &mut Visit<'_>) {
    let mut p = ParamVisits::default();
    walk(e, value, false, f, &mut p, u32::MAX);
    if p.edits.is_empty() {
        return;
    }
    p.check();
    p.tree.clear();
    walk(e, value, false, f, &mut p, u32::MAX);
    assert_eq!(p.cursor, p.ids.len());
}
fn source_parts(e: &mut Expr, f: &mut dyn FnMut(&mut Expr, Part)) {
    let mut p = ParamVisits::default();
    source_projection(e, &mut |x, part| {
        let scope = x.span().source_id;
        let role = match part {
            Part::Data => 0,
            Part::Url => 1,
            Part::Symbol => 3,
        };
        let id = p.node(u32::MAX, scope, role);
        p.edits.extend([id, scope]);
    });
    p.check();
    source_projection(e, &mut |x, _| {
        let id = p.ids[p.cursor] as usize;
        p.cursor += 1;
        assert_eq!(p.tree[3 * id + 1], x.span().source_id);
        f(
            x,
            match p.flags[id] {
                0 => Part::Data,
                1 => Part::Url,
                3 => Part::Symbol,
                _ => unreachable!(),
            },
        );
    });
}
