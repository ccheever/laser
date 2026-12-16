// A file-host handle lends a single opaque web-host ledger to K.
// File-host never supplies web-host test seeds.
use exact_store_api::{Batch, Refusal};
use exact_store_web::{Options, Pace};

pub(crate) const LIGHT: usize = 4096;

pub(crate) fn share(batch: &Batch, options: &Options) -> u64 {
    let mut totals = [0; 2];
    for (key, value) in batch.entries() {
        // Batch::new caps the entire submission at MAX_BATCH_BYTES.
        let key = u32::try_from(key.len()).unwrap();
        let value = u32::try_from(value.map_or(0, <[u8]>::len)).unwrap();
        fh_k::wh_entry(&mut totals, key, value).unwrap();
    }
    fh_k::wh_share(totals[0], totals[1], options.replay_bytes, options.replay_entries).unwrap()
}

#[derive(Default)]
pub(crate) struct Debt([u64; 14]);

impl Debt {
    fn send(&mut self, op: u32, p: Pace, x: u64, y: u64) {
        fh_k::wh_debt(
            &mut self.0, op, 0, p.added, p.shared, p.maintained, p.held, p.owes, x, y,
        ).unwrap();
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
        self.send(4, p, u64::from(owed), 0)
    }

    pub(crate) fn pay(&mut self, p: Pace, more: Option<bool>, step: Option<&Refusal>) {
        let more = match more {
            None => 0,
            Some(false) => 1,
            Some(true) => 2,
        };
        let step = match step {
            None => 0,
            Some(Refusal::Busy) => 1,
            Some(_) => 2,
        };
        self.send(5, p, more, step)
    }

    pub(crate) fn owed(&self) -> bool {
        fh_k::wh_query(&self.0, 4, 0, 0).unwrap() != 0
    }

    pub(crate) fn state(&self, bytes: usize) -> u32 {
        fh_k::wh_query(&self.0, 5, 0, bytes as u64).unwrap() as u32
    }
}
