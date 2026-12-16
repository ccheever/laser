// The calc owner projects the original expression and the environment
// without evaluating it. Read local insets only for requested edges.
pub(crate) fn svg_projection(c: Option<&Comparison>, env: &Env) -> (Vec<u64>, [u64; 5], Vec<u32>) {
    let tree = c.and_then(|v|v.node()).map(flattened).unwrap_or_default();
    let deps = laser_style::ks_calc_dependencies(&tree).unwrap();
    (tree,context(env,None),fields(env,deps|16,true))
}
