fn key(n: NodeKey) -> u64 {
    n.index as u64 | (n.generation as u64) << 32
}
fn parent_words(
    node: NodeKey,
    s: &BoxStyle,
    c: &Container,
    space: &ConstraintSpace,
    calc: &CalcTable,
) -> Vec<u32> {
    let mut d = child_words(node, s, s, c, calc);
    d[93] = s.align_content as u32;
    d[94] = bits(space.percent_basis.map(|x| x.is_some()));
    if let Available::Definite(v) = space.available[0] {
        d[95] = 1;
        d[96] = v.raw() as u32;
    }
    d
}
fn child_words(
    node: NodeKey,
    parent: &BoxStyle,
    s: &BoxStyle,
    c: &Container,
    calc: &CalcTable,
) -> Vec<u32> {
    let mut d = crate::item::new_words(parent, s, c, calc, false);
    d[92] = s.order as u32;
    d[97] = node.index;
    d[98] = node.generation;
    d
}
