fn reads<'a>(plan: &'a Plan, code: &[u8]) -> Reads<'a> {
    let mut result = Reads::default();
    let mut buf = vec![0; 64];
    let n = loop {
        let n = cli_k::cli_fp_reads(
            plan.read_code(code).0,
            plan.strings.len().try_into().unwrap(),
            &mut buf,
        )
        .unwrap();
        if n != -1 {
            break usize::try_from(n).unwrap();
        }
        assert!(buf.len() < u32::MAX as usize);
        buf.resize((buf.len() * 2).min(u32::MAX as usize), 0);
    };
    let mut target = &mut result;
    for pair in buf[..n].chunks_exact(2) {
        let id = pair[1] as usize;
        match pair[0] {
            34 => {
                result.stores.push((id, Reads::default()));
                target = &mut result.stores.last_mut().unwrap().1;
            }
            2 => target.strings.push(plan.strings.get(id).unwrap()),
            6 => target.slots.push(id),
            7 => target.derives.push(id),
            _ => unreachable!(),
        }
    }
    result
}
