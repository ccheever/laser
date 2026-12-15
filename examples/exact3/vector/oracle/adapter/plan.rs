fn value<'a>(plan: &'a Plan, code: exact_plan::Code) -> Value<'a> {
    let mut payload = [0];
    match ffi::vector_constant(plan.read_code(plan.code(code)).0, &mut payload).unwrap() {
        0 => Value::Bound,
        1 => Value::Num(f64::from_bits(payload[0])),
        2 => Value::Bool(payload[0] != 0),
        3 => Value::Str(plan.str(exact_plan::StrId(u32::try_from(payload[0]).unwrap()))),
        _ => unreachable!(),
    }
}

struct Children {
    offsets: Vec<u32>,
    sites: Vec<u32>,
}
impl Children {
    fn index(plan: &Plan) -> (Self, Vec<u32>) {
        let n = plan.nodes.len();
        let mut nodes = Vec::with_capacity(3 * n);
        for i in 0..n {
            let node = plan.node(NodesId(u32::try_from(i).expect("plan index exceeds u32")));
            nodes.extend([
                node.parent.map_or(u32::MAX, |p| p.0),
                node.order,
                u32::from(node.node_type),
            ]);
        }
        let mut offsets = vec![0; n + 1];
        let mut sites = vec![0; n];
        let mut roots = vec![0; n];
        let count = ffi::vector_plan_index(&nodes, &mut offsets, &mut sites, &mut roots, &mut vec![0; n]).unwrap();
        assert_ne!(count, u32::MAX);
        roots.truncate(count as usize);
        (Children { offsets, sites }, roots)
    }
    fn at(&self, site: u32) -> &[u32] {
        let i = site as usize;
        &self.sites[self.offsets[i] as usize..self.offsets[i + 1] as usize]
    }
}
