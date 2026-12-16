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
fn source_projection(
    e: &mut Expr,
    f: &mut dyn FnMut(&mut Expr, Part),
    actions: &mut impl Iterator<Item = u32>,
) {
    match actions.next().unwrap() {
        0 => f(e, Part::Data),
        1 => f(e, Part::Url),
        2 => f(e, Part::Symbol),
        3 => match e {
            Expr::Ternary(c, a, b, _)
            | Expr::Match {
                subject: c,
                some: a,
                none: b,
                ..
            } => {
                source_projection(c, f, actions);
                source_projection(a, f, actions);
                source_projection(b, f, actions);
            }
            Expr::Let { value, body, .. } => {
                source_projection(value, f, actions);
                source_projection(body, f, actions);
            }
            _ => unreachable!(),
        },
        _ => unreachable!(),
    }
}
fn source_parts(e: &mut Expr, f: &mut dyn FnMut(&mut Expr, Part)) {
    let mut actions = live::parts(e).into_iter();
    source_projection(e, f, &mut actions);
    assert!(actions.next().is_none());
}
