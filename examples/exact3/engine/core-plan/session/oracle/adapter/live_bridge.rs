impl PartialEq for TimeContext {
    fn eq(&self, other: &Self) -> bool {
        !k::cp_session_time_stage(
            true, false, self.epoch_at_zero.to_bits(), other.epoch_at_zero.to_bits(),
            self.utc_offset.to_bits(), other.utc_offset.to_bits(),
            self.locale.as_bytes(), other.locale.as_bytes(),
            self.time_zone.as_bytes(), other.time_zone.as_bytes(),
        ).unwrap()
    }
}

#[allow(unused_imports, dead_code)]
mod live_native {
    include!(concat!(env!("OUT_DIR"), "/live.rs"));
}

#[derive(Clone)]
struct Snapshot(alloc::rc::Rc<core::cell::RefCell<live_native::host::Session>>);

struct SnapshotLoan {
    meta: [u64; 4],
    key: Vec<u8>,
    rows: Vec<u64>,
    bytes: Vec<u8>,
}

impl Snapshot {
    fn new(
        mut meta: [u64; 4],
        key: &mut [u8],
        rows: &mut [u64],
        bytes: &mut [u8],
    ) -> Result<Self, CoreFault> {
        let mut host = live_native::host::Session::new(1).map_err(|_| CoreFault::AllocationRefused)?;
        host.create(0).map_err(|_| CoreFault::AllocationRefused)?;
        let status = host.send(0, 0, rows, bytes, key, &mut meta).unwrap();
        dispatch(Ok(status))?;
        Ok(Self(alloc::rc::Rc::new(core::cell::RefCell::new(host))))
    }

    fn query(&self, op: u32, meta: &mut [u64; 4]) -> bool {
        let fault = cfg!(debug_assertions) && op == 3;
        if fault && std::env::var("CP_LIVE_FAULT").as_deref() == Ok("skip") {
            return false;
        }
        let status = self.0.borrow_mut().send(0, op, &mut [], &mut [], &mut [], meta).unwrap();
        if fault && std::env::var("CP_LIVE_FAULT").as_deref() == Ok("reply") {
            meta[0] = 17f64.to_bits();
        }
        match status {
            0 => true,
            3 => false,
            code => panic!("live snapshot query {op} returned {code}"),
        }
    }

    fn lend(&self) -> Result<SnapshotLoan, CoreFault> {
        let mut meta = [0; 4];
        assert!(self.query(1, &mut meta));
        let mut rows = vec![0; meta[0] as usize];
        let mut bytes = vec![0; meta[1] as usize];
        let mut key = vec![0; meta[2] as usize];
        let status = self.0.borrow_mut().send(0, 2, &mut rows, &mut bytes, &mut key, &mut meta).unwrap();
        dispatch(Ok(status))?;
        Ok(SnapshotLoan { meta, key, rows, bytes })
    }
}

#[derive(Clone)]
pub(crate) struct LiveTimes {
    pub(crate) context: TimeContext,
    snapshot: Snapshot,
}

impl Default for LiveTimes {
    fn default() -> Self {
        Self {
            context: TimeContext::default(),
            snapshot: Snapshot::new([0; 4], &mut [], &mut [0], &mut []).unwrap(),
        }
    }
}
