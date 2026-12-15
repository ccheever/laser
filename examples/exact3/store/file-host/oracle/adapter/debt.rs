// Request, Service and the seed enum retain their Rust field projections
// for direct accesses in the original callers and tests.
use exact_store_api::{Batch, Durability, Refusal};
use exact_store_web::Options;
use fh_k::{FhBounds, FhCharge, FhRequest, FhService};

pub(crate) fn native_options(mut options: Options) -> Options {
    options.replay_bytes = fh_k::fh_native_options(options.replay_bytes).unwrap();
    options
}

impl Request {
    pub fn measure(batch: &Batch) -> Self {
        let mut request = fh_k::fh_begin().unwrap();
        let mut lengths = [0u32; 128];
        let mut pos = 0;
        for (key, value) in batch.entries() {
            lengths[pos] = key.len().try_into().unwrap();
            lengths[pos + 1] = value.map_or(0, <[u8]>::len).try_into().unwrap();
            pos += 2;
            if pos == lengths.len() {
                assert!(fh_k::fh_measure(&mut request, &lengths).unwrap());
                pos = 0;
            }
        }
        assert!(fh_k::fh_measure(&mut request, &lengths[..pos]).unwrap());
        Self {
            bytes: request.bytes,
            entries: request.entries,
        }
    }

    fn as_k(&self) -> FhRequest {
        FhRequest {
            bytes: self.bytes,
            entries: self.entries,
        }
    }
    pub fn record(&self) -> u64 {
        fh_k::fh_record(self.bytes, self.entries).unwrap()
    }
    pub fn light(&self) -> bool {
        fh_k::fh_light(self.bytes, self.entries).unwrap()
    }
    pub fn admit(
        &self,
        (records, entries, extent): (u64, u64, u64),
        options: &Options,
        durability: Durability,
    ) -> Result<(), Refusal> {
        let bounds = FhBounds {
            records,
            entries,
            extent,
            replay: options.replay_bytes,
            max_entries: options.replay_entries,
            pressure: options.backpressure_bytes,
        };
        match fh_k::fh_admit(self.as_k(), &bounds, durability as u32).unwrap() {
            0 => Ok(()),
            3 => Err(Refusal::BatchOutOfBounds),
            5 => Err(Refusal::Busy),
            other => panic!("invalid K reply {other}"),
        }
    }
}

fn extent(n: u64) -> Option<u64> {
    (n != 0).then_some(n)
}

impl Default for Service {
    fn default() -> Self {
        let s = fh_k::fh_service_default().unwrap();
        Self {
            owed: s.owed,
            fraction: s.fraction,
            rewrite_priced: s.rewrite_priced != 0,
            jumped: s.jumped.into(),
            need: [s.bulk_need != 0, s.light_need != 0],
            extent: [extent(s.bulk_extent), extent(s.light_extent)].into(),
            space: s.space != 0,
            waits: (s.waits != 0).into(),
            held: s.held.into(),
            #[cfg(any(test, feature = "observe"))]
            seed: ServiceSeed::default(),
        }
    }
}

impl Service {
    fn as_k(&self) -> FhService {
        let extents = self.extent.get();
        FhService {
            owed: self.owed,
            fraction: self.fraction,
            rewrite_priced: self.rewrite_priced.into(),
            jumped: self.jumped.get(),
            bulk_need: self.need[0].into(),
            light_need: self.need[1].into(),
            bulk_extent: extents[0].unwrap_or(0),
            light_extent: extents[1].unwrap_or(0),
            space: self.space.into(),
            waits: self.waits.get().into(),
            held: self.held.get(),
            #[cfg(any(test, feature = "observe"))]
            seed: self.seed as u32,
            #[cfg(not(any(test, feature = "observe")))]
            seed: 0,
        }
    }

    fn apply(&mut self, op: u32, request: FhRequest, charge: FhCharge, flag: bool) {
        let mut s = self.as_k();
        assert_eq!(
            fh_k::fh_service(&mut s, op, request, &charge, flag).unwrap(),
            1
        );
        self.owed = s.owed;
        self.fraction = s.fraction;
        self.rewrite_priced = s.rewrite_priced != 0;
        self.jumped.set(s.jumped);
        self.need = [s.bulk_need != 0, s.light_need != 0];
        self.extent
            .set([extent(s.bulk_extent), extent(s.light_extent)]);
        self.space = s.space != 0;
        self.waits.set(s.waits != 0);
        self.held.set(s.held);
    }

    fn query(&self, op: u32) -> u64 {
        fh_k::fh_service(
            &mut self.as_k(),
            op,
            FhRequest::default(),
            &FhCharge::default(),
            false,
        )
        .unwrap()
    }

    #[cfg(test)]
    pub(super) fn charge_state(&self) -> (u64, u64, bool) {
        (self.query(9), self.query(10), self.query(11) != 0)
    }
    pub fn wait_for_extent(&self, request: &Request, waits: bool) {
        let mut s = self.as_k();
        fh_k::fh_service(&mut s, 1, request.as_k(), &FhCharge::default(), waits).unwrap();
        self.extent
            .set([extent(s.bulk_extent), extent(s.light_extent)]);
    }
    pub fn extent_wait(&self) -> Option<u64> {
        extent(self.query(6))
    }
    pub fn needs_room(&self) -> bool {
        self.query(7) != 0
    }
    pub fn serving(&self) -> bool {
        self.query(8) != 0
    }
    pub fn jump(&self, bulk_waits: bool) -> bool {
        let mut s = self.as_k();
        let result = fh_k::fh_service(
            &mut s,
            5,
            FhRequest::default(),
            &FhCharge::default(),
            bulk_waits,
        )
        .unwrap();
        self.jumped.set(s.jumped);
        result != 0
    }
    pub fn committed(
        &mut self,
        request: &Request,
        owes: bool,
        near: bool,
        flush_records: Option<u64>,
        (rewrite_calls, list_full): (u64, bool),
        replay_room: u64,
    ) {
        let charge = FhCharge {
            owes: owes.into(),
            near: near.into(),
            filled: flush_records.unwrap_or(0),
            rewrite_calls,
            list_full: list_full.into(),
            replay_room,
        };
        self.apply(3, request.as_k(), charge, false);
    }
    pub fn refused(&mut self, request: &Request) {
        self.apply(2, request.as_k(), FhCharge::default(), false);
    }
    pub fn sliced(&mut self, more: bool, read_split: bool) {
        let charge = FhCharge {
            owes: read_split.into(),
            ..FhCharge::default()
        };
        self.apply(4, FhRequest::default(), charge, more);
    }
}
