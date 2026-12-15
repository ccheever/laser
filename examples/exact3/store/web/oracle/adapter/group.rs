use crate::k;

fn group_meter(event: u32, bytes: u64) {
    #[cfg(any(test, feature = "observe"))]
    super::CRC32_BYTES.with(|cell| {
        let mut m = [cell.get()];
        assert!(k::sw_group_work(&mut m, event, bytes).unwrap());
        cell.set(m[0]);
    });
    #[cfg(not(any(test, feature = "observe")))]
    let _ = (event, bytes);
}

#[derive(Clone, Debug)]
pub struct Group {
    state: [u64; 10],
    copy: Vec<u8>,
    // The crate-private tests inspect this projection directly.
    end: u64,
}

impl Group {
    fn init(ids: Ids, place: u64, after: bool) -> Self {
        let mut state = [0; 10];
        assert!(k::sw_group_at(
            &mut state,
            ids.store as u64,
            (ids.store >> 64) as u64,
            ids.file,
            ids.session,
            place,
            after
        )
        .unwrap());
        Self {
            state,
            copy: Vec::new(),
            end: state[5],
        }
    }
    pub fn new(ids: Ids) -> Self {
        Self::at(ids, UNIT as u64)
    }
    pub fn at(ids: Ids, place: u64) -> Self {
        Self::init(ids, place, false)
    }
    pub fn after_group(ids: Ids, place: u64) -> Self {
        Self::init(ids, place, true)
    }
    pub fn place(&self) -> u64 {
        k::sw_group_view(&self.state, 0).unwrap()
    }
    pub fn covered_end(&self) -> u64 {
        k::sw_group_view(&self.state, 1).unwrap()
    }
    pub fn owes(&self) -> bool {
        k::sw_group_view(&self.state, 2).unwrap() != 0
    }
    pub fn open(&self) -> bool {
        k::sw_group_view(&self.state, 3).unwrap() != 0
    }
    fn charge(&mut self, bytes: &[u8], host: bool) {
        let n = k::sw_group_copy(&self.state, bytes.len() as u32).unwrap();
        self.copy.resize(n as usize, 0);
        assert!(k::sw_group_charge(&mut self.state, bytes, host, &mut self.copy).unwrap());
        self.end = self.state[5];
    }
    pub fn append(&mut self, logical: u64, data: &[u8]) -> (u64, Vec<u8>) {
        let at = self.end;
        let size = k::sw_group_size(&self.state, data.len() as u32, false).unwrap();
        let mut bytes = vec![0; size as usize];
        assert!(k::sw_group_append(&self.state, logical, data, &mut bytes).unwrap());
        group_meter(0, data.len() as u64);
        self.charge(&bytes, false);
        (at, bytes)
    }
    pub fn host(&mut self, data: Vec<u8>) -> (u64, Vec<u8>, u64) {
        let at = self.end;
        let size = k::sw_group_size(&self.state, data.len() as u32, true).unwrap();
        let mut bytes = vec![0; size as usize];
        let primary = k::sw_group_host(&self.state, &data, &mut bytes).unwrap();
        assert_ne!(primary, u64::MAX);
        group_meter(1, 0);
        self.charge(&bytes, true);
        (at, bytes, primary)
    }
    pub fn barrier(&mut self) -> Option<(u64, Vec<u8>)> {
        let at = k::sw_group_barrier(&mut self.state).unwrap();
        self.end = self.state[5];
        (at != u64::MAX).then(|| (at, std::mem::take(&mut self.copy)))
    }
    pub fn settled(&mut self) {
        assert!(k::sw_group_settled(&mut self.state).unwrap());
    }
    pub fn floor(&mut self, logical: u64) -> Option<(u64, Vec<u8>)> {
        self.floor_if(0, logical)
    }
    pub fn close(&mut self, logical: u64) -> Option<(u64, Vec<u8>)> {
        self.floor_if(1, logical)
    }
    #[cfg(any(test, feature = "observe"))]
    pub fn floor_anyway(&mut self, logical: u64) -> Option<(u64, Vec<u8>)> {
        self.floor_if(2, logical)
    }
    fn floor_if(&mut self, mode: u32, logical: u64) -> Option<(u64, Vec<u8>)> {
        let at = self.end;
        let size = k::sw_group_due(&self.state, mode).unwrap();
        if size == 0 {
            return None;
        }
        let mut bytes = vec![0; size as usize];
        assert!(k::sw_group_floor(&mut self.state, mode, logical, &mut bytes).unwrap());
        self.end = self.state[5];
        group_meter(2, 0);
        Some((at, bytes))
    }
    pub fn reservation(&self, end: u64, extent: u64, prefix: u64, record: usize) -> u64 {
        k::sw_group_reservation(&self.state, end, extent, prefix, record as u64).unwrap()
    }
}

pub fn replay_by(
    b: &[u8],
    ids: &Ids,
    from: usize,
    until: Option<usize>,
    chain: Chain,
) -> Result<Replay, Refusal> {
    let mut c = [0; 26];
    let size = |which| k::sw_chain_size(b.len() as u32, which).unwrap() as usize;
    let mut data = vec![0; size(0)];
    let mut cache = vec![0; size(1)];
    let mut kept = vec![0; size(2)];
    let mut rows = vec![0; size(3)];
    let status = k::sw_replay_by(
        b,
        ids.store as u64,
        (ids.store >> 64) as u64,
        ids.file,
        from as u64,
        until.map_or(u64::MAX, |n| n as u64),
        chain as u32,
        &mut c,
        &mut data,
        &mut cache,
        &mut kept,
        &mut rows,
    )
    .unwrap();
    group_meter(3, c[4]);
    k::outcome(status)?;
    let mut segments: Vec<Segment> = Vec::with_capacity(c[15] as usize);
    for row in rows.chunks_exact(4).take(c[13] as usize) {
        if row[1] == u64::MAX {
            let mut logical = vec![0; UNIT];
            let mut head = [0; 2];
            assert!(k::sw_chain_segment(b, row, &mut head, &mut logical).unwrap());
            segments.push(Segment {
                number: head[0] as u32,
                frame: head[1] as usize,
                logical,
                records: Vec::new(),
                group_starts: Vec::new(),
            });
        } else {
            let seg = segments.last_mut().unwrap();
            let at = row[1] as usize;
            let n = row[2] as usize;
            if row[3] != 0 {
                seg.group_starts.push(at);
            }
            seg.records.push((at, n));
            let old = seg.logical.len();
            seg.logical.resize(at + n, 0);
            assert!(k::sw_chain_record(b, row, &mut seg.logical[old..]).unwrap());
        }
    }
    Ok(Replay {
        segments,
        end: c[5] as usize,
        zero: c[22] != 0,
        fresh: c[17] != 0,
        copied_end: (c[25] != 0).then_some((c[8], c[16])),
        floor: (c[20] != 0).then_some(c[20] as usize),
    })
}
