fn options(args: &[String]) -> Option<Options<'_>> {
    let mut bytes = Vec::new();
    let mut offsets = Vec::new();
    for arg in args {
        offsets.push(bytes.len());
        bytes.extend(arg.as_bytes());
        bytes.push(0);
    }
    let mut slots = [0; 8];
    if crate::k_options::cli_build_options(&bytes, &mut slots).unwrap() != 0 {
        return None;
    }
    let get = |i: usize| {
        let at = slots[i];
        (at != u32::MAX).then(|| args[offsets.binary_search(&(at as usize)).unwrap()].as_str())
    };
    Some(Options {
        input: get(0).unwrap(),
        output: get(1),
        json: slots[2] & 1 != 0,
        errors_only: slots[2] & 2 != 0,
        map: slots[2] & 4 != 0,
        stdin: slots[2] & 8 != 0,
        stdin_as: get(3),
        entry: get(4),
        profile: if slots[5] == 1 {
            contract_lower::Profile::Terminal
        } else {
            contract_lower::Profile::Web
        },
        dev: slots[2] & 16 != 0,
        skip_typecheck: slots[2] & 32 != 0,
        dep_root: get(6),
        target: get(7),
    })
}
