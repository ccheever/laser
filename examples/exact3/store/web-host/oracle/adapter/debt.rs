use kbridge::ffi as k;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub(crate) enum Seed {
    #[default]
    Sound,
    PaysNothing,
    PaysAll,
    Flat,
    ByExtent,
    RefusalRests,
    BusyOwesNothing,
    BusyOwesAll,
    StepDropped,
    OwnSizeOwesNothing,
    RateOnce,
    CommitClears,
    StaysStopped,
    OpenOwesNothing,
    AheadUnpaid,
    FliesAtRest,
    AheadWhole,
    FliesOn,
    Unfloated,
    FloatUnbounded,
    FloatByCommits,
    FloatsLarge,
    FloatStands,
    FloatsOnce,
    FloatTenth,
    RangeRests,
    Unshared,
    HoldsLight,
    FlushHolds,
}
use exact_store_api::{Batch, Refusal};
use exact_store_web::{Options, Pace};
pub(crate) const THIRD: u64 = 1 << 20;
pub(crate) const SMALL: u64 = 16;
pub(crate) const LIGHT: usize = 4096;
pub(crate) const FLAT: u64 = 40;
pub(crate) const FLOAT: u64 = 15;
pub(crate) const SHARE: (u64, u64) = (5, 6);
pub(crate) fn rate(size: u64) -> u64 {
    k::wh_rate(size).unwrap()
}
pub(crate) fn share(batch: &Batch, options: &Options) -> u64 {
    let mut totals = [0; 2];
    for (key, value) in batch.entries() {
        k::wh_entry(
            &mut totals,
            key.len() as u32,
            value.map_or(0, |v| v.len()) as u32,
        )
        .unwrap();
    }
    k::wh_share(
        totals[0],
        totals[1],
        options.replay_bytes,
        options.replay_entries,
    )
    .unwrap()
}
#[derive(Default)]
pub(crate) struct Debt {
    pub(crate) seed: Seed,
    d: [u64; 14],
}
impl Debt {
    fn send(&mut self, op: u32, p: Pace, x: u64, y: u64) {
        k::wh_debt(
            &mut self.d,
            op,
            self.seed as u32,
            p.added,
            p.shared,
            p.maintained,
            p.held,
            p.owes,
            x,
            y,
        )
        .unwrap();
    }
    pub(crate) fn open(&mut self, p: Pace, size: u64) {
        self.send(1, p, size, 0)
    }
    pub(crate) fn charge(&mut self, p: Pace, size: u64, bytes: usize) {
        self.send(2, p, size, bytes as u64)
    }
    pub(crate) fn refuse(&mut self, p: Pace, size: u64, share: u64) {
        self.send(3, p, size, share)
    }
    pub(crate) fn read(&mut self, owed: bool, p: Pace) {
        self.send(4, p, owed as u64, 0)
    }
    pub(crate) fn pay(&mut self, p: Pace, more: Option<bool>, step: Option<&Refusal>) {
        self.send(
            5,
            p,
            match more {
                None => 0,
                Some(false) => 1,
                Some(true) => 2,
            },
            match step {
                None => 0,
                Some(Refusal::Busy) => 1,
                _ => 2,
            },
        )
    }
    fn query(&self, op: u32, bytes: usize) -> u64 {
        k::wh_query(&self.d, op, self.seed as u32, bytes as u64).unwrap()
    }
    pub(crate) fn resting(&self) -> bool {
        self.query(1, 0) != 0
    }
    pub(crate) fn waited(&self) -> u64 {
        self.query(2, 0)
    }
    pub(crate) fn lent(&self) -> u64 {
        self.query(3, 0)
    }
    pub(crate) fn owed(&self) -> bool {
        self.query(4, 0) != 0
    }
    pub(crate) fn state(&self, bytes: usize) -> u32 {
        self.query(5, bytes) as u32
    }
}
