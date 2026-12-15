fn buffered(l: &Ledger) -> Option<Presentation> {
    l.pictures[0].early.clone()
}
fn surface(runs: &[(SubmissionId, SurfaceId)], id: SubmissionId, current: SurfaceId) -> SurfaceId {
    let mut l = Ledger::default();
    for &(start, value) in runs {
        l.submitted(start, value);
    }
    l.drawn_for(id, current)
}
