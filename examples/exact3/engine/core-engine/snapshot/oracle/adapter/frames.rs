fn frames_to_steps(frames: &[Rc<DevFrame>]) -> Vec<SsrInstanceStep> {
    let mut labels = Vec::new();
    let mut keys = Vec::new();
    for (i, f) in frames.iter().enumerate() {
        let (tag, region, arm) = match f.as_ref() {
            DevFrame::When { region, arm, .. } => (0, *region, *arm as u32),
            DevFrame::Row { region, .. } => (1, *region, 0),
            DevFrame::Bound { region, arm, .. } => (2, *region, *arm as u32),
            DevFrame::ComponentUse { .. } => (3, 0, 0),
        };
        labels.extend([tag, i as u32, region, arm, 0, 0, 0]);
        keys.push(i as u32);
    }
    let mut path = vec![0; 3 * frames.len()];
    let count = snapshot_abi::snapshot::ce_dev_style_snapshot_view_site_path(
        &labels,
        &keys,
        frames.len() as u32,
        &mut path,
    )
    .unwrap();
    assert!(count >= 0);
    path[..3 * count as usize]
        .chunks_exact(3)
        .map(|row| {
            let region = RegionsId(row[1]);
            if row[0] == 1 {
                SsrInstanceStep::Arm {
                    region,
                    arm: Some(row[2] as usize),
                }
            } else {
                let DevFrame::Row { key_value, .. } = frames[row[2] as usize].as_ref() else {
                    unreachable!()
                };
                SsrInstanceStep::Row {
                    region,
                    key: key_value.clone(),
                }
            }
        })
        .collect()
}
