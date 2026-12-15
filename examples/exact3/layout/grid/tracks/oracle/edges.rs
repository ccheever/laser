
// These vectors are run in the private module on both sides.
#[cfg(test)]
mod audit_edges {
    use super::*;

    fn auto() -> Track {
        Track::new(0, (0, None), &[], None, &CalcTable::default()).unwrap().0
    }

    fn spread(tracks: &[Track], first: usize, target: i32, flexible: bool,
              stage: IntrinsicStage, group: usize) -> Vec<(usize, i64)> {
        let mut plan = PlannedTracks::default();
        plan.ensure_len(tracks.len());
        let mut span = Spread::new(first..tracks.len(), stage, LayoutUnit::from_raw(target),
                                   LayoutUnit::ZERO, flexible, group);
        let mut budget = Budget::new(u32::MAX);
        for _ in 0..100 * (tracks.len() + 1) {
            if span.step(tracks, &mut plan, &mut budget) {
                let mut out = Vec::new();
                while let Some(row) = plan.pop() { out.push(row); }
                out.reverse();
                assert!(plan.is_empty());
                return out;
            }
        }
        panic!("unfinished span");
    }

    #[test]
    fn plan_4097() {
        let mut p = PlannedTracks::default();
        p.ensure_len(4097);
        assert!(p.is_empty());
    }

    #[test]
    fn plan_html() {
        let mut p = PlannedTracks::default();
        p.ensure_len(32767);
        assert!(p.is_empty());
    }

    #[test]
    fn full_range() {
        let rows: Vec<_> = (0..4097).map(|_| auto()).collect();
        let out = spread(&rows, 0, 40970, false, IntrinsicStage::Minimum, 1);
        assert_eq!(out, (0..4097).map(|i| (i, 10)).collect::<Vec<_>>());
    }

    #[test]
    fn last_row() {
        let rows: Vec<_> = (0..4097).map(|_| auto()).collect();
        assert_eq!(spread(&rows, 4096, 100, false, IntrinsicStage::Minimum, 1), [(4096, 100)]);
    }

    #[test]
    fn negative() {
        let rows = [-100, 200].map(|w| Track { max: Breadth::Flex(w), ..auto() });
        assert_eq!(spread(&rows, 0, 1000, true, IntrinsicStage::Minimum, 1), [(0, 499), (1, 501)]);
    }

    #[test]
    fn high_word() {
        let rows = [0, 1].map(|i| Track::new(i, (2, Some(&GridTrackSize::Fr(1048576.))),
                                  &[], None, &CalcTable::default()).unwrap().0);
        assert_eq!(spread(&rows, 0, 1000, true, IntrinsicStage::Minimum, 1), [(0, 500), (1, 500)]);
    }

    #[test]
    fn wide_group() {
        let mut t = auto();
        let group = u32::MAX as usize + 1;
        IntrinsicStage::MinLimit.apply(&mut t, 100, group);
        assert_eq!(t.limit().raw(), 100);
        assert_eq!(t.growing_limit_group as usize, group);
        IntrinsicStage::MinLimit.apply(&mut t, 101, usize::MAX);
        IntrinsicStage::Minimum.apply_single_track_base(&mut t, LayoutUnit::ZERO, false);
        assert_eq!(t.growing_limit_group as usize, group);
        let tracks = [t, auto()];
        assert_eq!(spread(&tracks, 0, 201, false, IntrinsicStage::MaxLimit, group), [(1, 50), (0, 151)]);
        assert_eq!(spread(&tracks, 0, 201, false, IntrinsicStage::MaxLimit, 0), [(1, 100)]);
    }
}
