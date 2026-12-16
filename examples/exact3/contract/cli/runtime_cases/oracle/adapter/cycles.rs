pub(super) fn check_function_cycles(file: &File) -> Result<(), TypeError> {
    let graph = runtime_graph::Graph::functions(file);
    let mut work = vec![0; file.fns.len() * 5];
    let mut bytes = vec![0; 256];
    loop {
        let result = cycles::ct_checks_cycles(
            &graph.words, graph.names.as_bytes(), &[], &[], &[], &mut work, &mut bytes
        ).unwrap();
        if result == u64::MAX {
            let size = (bytes.len() * 2).min(u32::MAX as usize);
            assert!(size > bytes.len());
            bytes.resize(size, 0);
            continue;
        }
        if result == 0 {
            return Ok(());
        }
        bytes.truncate(usize::try_from(result & u64::from(u32::MAX)).unwrap());
        return Err(TypeError {
            id: "type-fn-recursive",
            message: String::from_utf8(bytes).unwrap(),
            span: graph.sites[(result >> 32) as usize - 1],
        });
    }
}
