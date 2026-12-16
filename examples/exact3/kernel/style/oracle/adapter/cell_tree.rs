
// Older cell readers consume already sampled preorder words. Keep
// dependency selection and environment evaluation in calc's K calls.
pub(crate) fn cell_tree(n: &Node, env: &Env) -> Vec<u64> {
    let mut tree = flattened(n);
    let mask = k::ks_calc_dependencies(&tree).unwrap();
    let source = fields(env, mask, true);
    if !source.is_empty() {
        // Status 2 leaves a missing-node marker for ks_cells_evaluate.
        assert_ne!(k::ks_calc_resolve(&mut tree, &source).unwrap(), 0);
    }
    tree
}
