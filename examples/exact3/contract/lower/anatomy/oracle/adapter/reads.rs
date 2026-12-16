fn reads(e: &Expr, bound: &mut Vec<String>, inside: bool, out: &mut Vec<String>) {
    let mut input = AnatomyInput::new(e, bound);
    let prior: Vec<_> = out.iter().map(|s| input.name(s)).collect();
    let mut slots = vec![0; input.nodes.len() * 4];
    let mut names = vec![0; input.names.len()];
    let n = cl_ffi::cl_anatomy_reads(
        &input.data, &input.bindings, inside, &prior, &mut slots, &mut names,
    ).unwrap();
    out.extend(names[..n as usize].iter().map(|&i| input.names[i as usize].clone()));
}
