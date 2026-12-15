fn grouped(names: &[String], components: &[u32]) -> Vec<(String, Vec<usize>)> {
    let data = cl_ffi::pairs(names.iter().map(|s| (s.as_str(), "")));
    let mut slots = vec![0; 5 * (2 * names.len() + 1)];
    let mut rows = vec![0; names.len() * 2];
    let n = cl_ffi::cl_params_owners(&data, components, &mut slots, &mut rows).unwrap();
    let mut result: Vec<(String, Vec<usize>)> = vec![];
    for pair in rows[..2 * n as usize].chunks_exact(2) {
        let i = pair[1] as usize;
        if pair[0] as usize == result.len() {
            result.push((names[i].clone(), vec![]));
        }
        result[pair[0] as usize].1.push(components[i] as usize);
    }
    result
}
