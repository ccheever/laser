fn frames_to_steps(p: &Projection, leaf: u32) -> Vec<SsrInstanceStep> {
    p.path(leaf, false)
        .chunks_exact(3)
        .map(|row| {
            let region = RegionsId(row[1]);
            if row[0] == 1 {
                SsrInstanceStep::Arm {
                    region,
                    arm: Some(row[2] as usize),
                }
            } else {
                SsrInstanceStep::Row {
                    region,
                    key: p.values[row[2] as usize - 1].clone(),
                }
            }
        })
        .collect()
}
