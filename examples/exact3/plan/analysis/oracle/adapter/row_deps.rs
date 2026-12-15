pub fn row_dependencies(p: &exact_plan::Plan, r: exact_plan::RegionsId) -> RowDependencies {
    let d = super::call(super::pa_scans, 3, &super::wire::pack(p, r.0));
    let inputs = d[9..]
        .chunks_exact(5)
        .map(|a| {
            let i = super::word(&a[1..]);
            match a[0] {
                0 => Input::Slot(i),
                1 => Input::Derive(i),
                2 => Input::Resource(i),
                3 => Input::PendingResource(i),
                4 => Input::PendingMutation(i),
                5 => Input::FailedResource(i),
                6 => Input::Clock,
                _ => unreachable!(),
            }
        })
        .collect();
    RowDependencies {
        inputs,
        outer_frames: super::bits(&d),
        opaque: d[8] != 0,
    }
}
