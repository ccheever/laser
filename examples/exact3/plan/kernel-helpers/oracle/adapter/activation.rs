pub fn runtime_kept(p: &Plan) -> bool {
    crate::k::kh_runtime_kept(&crate::pack::plan(p, &[])).unwrap()
}
pub fn offers_tools(p: &Plan) -> bool {
    let data = crate::pack::plan(p, &[]);
    let (mut j, mut d) = crate::scratch(&data);
    crate::k::kh_offers_tools(&data, &mut j, &mut d).unwrap() == 1
}
pub fn wake(plan: &Plan) -> Option<Vec<Media>> {
    use crate::{k, pack};
    use exact_plan_analysis::viewport::FIELDS;
    use exact_plan_analysis::viewport_reads::Constant;
    let p = pack::wake(plan);
    let mut q = vec![0; 8 * p.len()];
    let mut rows = vec![0; 3 * p.len()];
    let count = loop {
        let n = k::kh_wake(&p, &mut q, &mut rows).unwrap();
        if n == u32::MAX {
            return None;
        }
        if n != u32::MAX - 1 {
            break n;
        }
        rows.resize(rows.len() * 2, 0);
    };
    rows[..3 * count as usize]
        .chunks_exact(3)
        .map(|row| {
            let mut dst = [0; 512];
            let n = k::kh_query(&p, row[0], row[1], row[2], &mut dst).unwrap();
            if n == u32::MAX {
                return None;
            }
            let at = row[2] as usize;
            let constant = match p[at] {
                0 => Constant::Number(f64::from_le_bytes(p[at + 1..at + 9].try_into().unwrap())),
                1 => Constant::Bool(p[at + 1] != 0),
                2 => Constant::Str(
                    plan.str(exact_plan::StrId(u32::from_le_bytes(
                        p[at + 1..at + 5].try_into().unwrap(),
                    )))
                    .into(),
                ),
                _ => unreachable!(),
            };
            Some(Media {
                query: std::str::from_utf8(&dst[..n as usize]).unwrap().into(),
                fact: FIELDS[row[0] as usize - 1],
                op: exact_plan::Opcode::from_wire(row[1] as u8).unwrap(),
                constant,
            })
        })
        .collect()
}
