// Pages borrow parallel storage. K writes only numeric rows. The Owner
// array keeps the corresponding canonical Rust loans alive through drain.
#[derive(Default)]
pub(crate) struct Notices {
    rows: Vec<k::RcPoseNotice>,
    loans: Vec<Owner>,
    page: k::RcNoticePage,
}
impl Notices {
    fn seal(&mut self) {
        let live = |n: usize| {
            if n == 0 {
                0
            } else {
                ((n - 1) % u32::MAX as usize + 1) as u32
            }
        };
        let count = live(self.rows.len());
        let committed = k::rc_notice_drain(&mut self.page, count, live(self.loans.len())).unwrap();
        assert_eq!(committed, u64::from(count));
    }
    // A spatial observer receives a row index without a producer part.
    pub(crate) fn push(&mut self, change: OwnerChange) {
        self.publish(None, change);
    }
    pub(super) fn publish(
        &mut self,
        part: Option<u32>,
        (scope, owner, pose, kind, added): OwnerChange,
    ) {
        if self.page.used == u32::MAX {
            self.seal();
        }
        let first = self.rows.len() - self.page.used as usize;
        let (kind, index) = match kind {
            PoseUse::Sync => (0, 0),
            PoseUse::Break => (1, 0),
            PoseUse::Order(i) => (2, i),
            PoseUse::Bound(i) => (3, i),
        };
        self.rows.push(Default::default());
        assert!(k::rc_notice_append(
            &mut self.page,
            &mut self.rows[first..],
            scope.map_or(0, |s| u64::from(s.0) + 1),
            pose,
            kind,
            index,
            part.unwrap_or_default(),
            part.is_some(),
            added
        )
        .unwrap());
        self.loans.push(owner);
    }
    pub(crate) fn drain(
        &mut self,
        _: std::ops::RangeFull,
    ) -> impl Iterator<Item = OwnerChange> + '_ {
        self.seal();
        self.rows
            .drain(..)
            .zip(self.loans.drain(..))
            .enumerate()
            .map(|(i, (r, owner))| {
                assert_eq!(r.change.owner as usize, i % u32::MAX as usize);
                let scope = (r.view != 0).then_some(exact_game_core::ViewId(r.change.scope));
                let kind = match r.kind {
                    0 => PoseUse::Sync,
                    1 => PoseUse::Break,
                    2 => PoseUse::Order(r.index),
                    3 => PoseUse::Bound(r.index),
                    _ => unreachable!(),
                };
                (scope, owner, r.pose, kind, r.change.removed == 0)
            })
    }
}
