fn anatomy_leaves(e: &Expr) -> Vec<&Expr> {
    let input = AnatomyInput::new(e, &[]);
    let n = input.nodes.len();
    let mut slots = vec![0; n * 4];
    let mut tree = vec![0; n * 4];
    let mut capacity = n;
    loop {
        let mut dst = vec![0; capacity];
        let mut work = vec![0; capacity * 5];
        let used = cl_ffi::cl_anatomy_leaves(
            &input.data, &input.bindings, 0, &mut slots, &mut tree, &mut work, &mut dst,
        ).unwrap();
        if used == u32::MAX - 1 {
            capacity = capacity.checked_mul(2).unwrap();
            continue;
        }
        return dst[..used as usize].iter().map(|&i| input.nodes[i as usize]).collect();
    }
}
