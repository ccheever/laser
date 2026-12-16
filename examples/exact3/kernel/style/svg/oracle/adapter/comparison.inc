// Append inside the scratch calc module for private Node::children.
// Only environment leaves are read through the environment provider.
pub(crate) fn svg_projection(c: &Comparison, env: &Env, basis: f32) -> (Vec<u64>, [u64; 5]) {
    fn append(node: &Node, env: &Env, dst: &mut Vec<u64>) {
        let header = svg_tag(node);
        let (header, bits) = match node {
            Node::Value(n, _) => (header, n.to_bits()),
            Node::Env(term) => match term.value(env) {
                Some(n) => (header, n.to_bits()),
                None => (header | (1u64 << 32), 0),
            },
            _ => (header, 0),
        };
        dst.extend([header, bits]);
        for child in node.children() {
            append(child, env, dst);
        }
    }
    let mut pairs = Vec::new();
    append(c.node().expect("resolved comparison"), env, &mut pairs);
    (pairs, svg_context(env, Some(f64::from(basis))))
}
