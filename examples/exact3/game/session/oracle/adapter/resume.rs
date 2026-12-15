pub(super) fn check(held: &[Held]) -> Result<(), Refusal> {
    let rows: Vec<u32> = held
        .iter()
        .flat_map(|h| match h {
            Held::Bindings(_) => [1, 0, 0, 0],
            Held::Pad(i, _) => [2, *i, 0, 0],
            Held::PadButton(i, _) => [3, *i, 0, 0],
            Held::PadAxis(i, a, x) => [4, *i, *a as u32, x.to_bits()],
            Held::Contact(c) => [5, c.view, 0, 0],
            _ => [0; 4],
        })
        .collect();
    let status = crate::ffi::gs_resume_check(&rows).unwrap();
    if status == 0 {
        return Ok(());
    }
    let h = &held[(status >> 32) as usize];
    Err(match (status as u32, h) {
        (181, Held::Pad(i, _)) => pad_joined(*i),
        (182, _) => pad_absent(h.pad().unwrap()),
        (185, Held::PadAxis(i, a, _)) => axis_twice(*i, a.as_str()),
        (186, Held::PadAxis(i, a, _)) => axis_unheld(*i, a.as_str()),
        (187, _) => contacts_two(),
        (188, _) => named_late(),
        _ => unreachable!(),
    })
}
