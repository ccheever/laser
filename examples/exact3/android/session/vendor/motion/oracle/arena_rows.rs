pub(super) fn rel_row(r: Relation) -> [u64; 5] {
    match r {
        Relation::Simultaneous(a, b) => [0, a.0 as u64, b.0 as u64, 0, 0],
        Relation::Exclusive {
            winner: a,
            loser: b,
        } => [1, a.0 as u64, b.0 as u64, 0, 0],
        Relation::Sequence {
            first: a,
            second: b,
            mode: SequenceMode::OnFirstBegan,
        } => [2, a.0 as u64, b.0 as u64, 0, 0],
        Relation::Sequence {
            first: a,
            second: b,
            mode: SequenceMode::OnFirstEnded { max_gap_s: g },
        } => [2, a.0 as u64, b.0 as u64, 1, g.to_bits()],
        Relation::RequireFailure {
            waiter: a,
            dependency: b,
        } => [3, a.0 as u64, b.0 as u64, 0, 0],
    }
}
pub(super) fn sample_row(s: PointerSample, h: &[u64]) -> Vec<u64> {
    let mut words = vec![
        s.pointer_id as u64,
        s.phase as u64,
        s.x.to_bits(),
        s.y.to_bits(),
        s.time_s.to_bits(),
        s.edge.leading.to_bits(),
        s.edge.trailing.to_bits(),
    ];
    words.extend(h);
    words
}
