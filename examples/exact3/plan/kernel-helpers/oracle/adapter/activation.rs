pub fn runtime_kept(p: &Plan) -> bool {
    crate::k::kh_runtime_kept(&crate::pack::plan(p, &[])).unwrap()
}
pub fn offers_tools(p: &Plan) -> bool {
    let data = crate::pack::plan(p, &[]);
    let (mut j, mut d) = crate::scratch(&data);
    crate::k::kh_offers_tools(&data, &mut j, &mut d).unwrap() == 1
}
pub fn wake(plan: &Plan) -> Option<Vec<Media>> {
    use exact_plan_analysis::viewport::FIELDS;
    use exact_plan_analysis::viewport_reads::Constant;
    let p = crate::pack::wake(plan);
    let mut q = vec![0; 2 * p.len()];
    let mut reads = vec![0; p.len() + 24];
    let mut dst = vec![0; p.len() + 24];
    let n = loop {
        let n = crate::k::kh_wake(&p, &mut q, &mut reads, &mut dst).unwrap();
        if n != u32::MAX {
            break n;
        }
        q.resize(q.len() * 2, 0);
        reads.resize(reads.len() * 2, 0);
        dst.resize(dst.len() * 2, 0);
    };
    if dst[0] == 0 {
        return None;
    }
    let mut rows = vec![];
    let mut b = crate::Read(&dst[1..n as usize]);
    while !b.0.is_empty() {
        let fact = FIELDS[b.0[0] as usize];
        let op = exact_plan::Opcode::from_wire(b.0[1]).unwrap();
        let kind = b.0[2];
        b.0 = &b.0[3..];
        let len = b.word() as usize;
        let v = b.0.split_off(..len).unwrap();
        let constant = match kind {
            0 => Constant::Number(f64::from_le_bytes(v.try_into().unwrap())),
            1 => Constant::Bool(v[0] != 0),
            2 => Constant::Str(std::str::from_utf8(v).unwrap().into()),
            _ => unreachable!(),
        };
        rows.push(Media {
            fact,
            op,
            constant,
            query: b.string(),
        });
    }
    Some(rows)
}
