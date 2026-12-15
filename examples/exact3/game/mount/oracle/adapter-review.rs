fn buffered(l: &Ledger) -> Option<Presentation> {
    match l.s[169] {
        0 => None,
        1 => Some(Presentation::NotReported),
        2 => Some(Presentation::PresentSkipped),
        3 => Some(Presentation::Presented { at: l.s[170] }),
        _ => unreachable!(),
    }
}
fn surface(runs: &[(SubmissionId, SurfaceId)], id: SubmissionId, current: SurfaceId) -> SurfaceId {
    let data: Vec<u64> = runs
        .iter()
        .flat_map(|(i, s)| [i.0, u64::from(s.0)])
        .collect();
    crate::drawn_for(&data, id, current)
}
