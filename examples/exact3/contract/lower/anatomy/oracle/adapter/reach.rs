pub fn reach(folding: &exact_forma::Folding, name: &str) -> Vec<String> {
    let (tokens, edges, start, keys) = project(folding, name);
    let mut stack = vec![0; keys.len()];
    let mut output = vec![0; keys.len()];
    let used =
        cl_ffi::cl_anatomy_slot_reach(&tokens, &edges, start, &mut stack, &mut output).unwrap();
    output[..used as usize]
        .iter()
        .map(|i| keys[*i as usize].clone())
        .collect()
}
