#[derive(Default)]
struct Requests {
    bytes: Vec<u8>,
    fault: Option<Refusal>,
}
#[derive(Clone, Default)]
pub struct Files(Rc<RefCell<Requests>>);
fn decode_crash(b: &mut &[u8]) -> Crash {
    let base = (0..num(b))
        .map(|_| (num(b), Rc::new(field(b).to_vec())))
        .collect();
    let ops = (0..num(b))
        .map(|_| {
            let kind = b[0];
            *b = &b[1..];
            let id = num(b);
            let at = num(b) as usize;
            let bytes = field(b);
            let op = match kind {
                1 => Op::Write(at, bytes.into()),
                2 => Op::Resize(at),
                3 => Op::LoseName,
                4 => Op::Remove,
                _ => unreachable!(),
            };
            (id, op)
        })
        .collect();
    Crash { base, ops }
}
fn call_tag(kind: Call) -> u32 {
    match kind {
        Call::Write => 3,
        Call::Truncate => 4,
        Call::Flush => 5,
        Call::InsideFlush => 6,
    }
}
impl Files {
    fn request(
        &self,
        tag: u8,
        id: u32,
        at: u64,
        n: usize,
        data: &[u8],
        keep: bool,
    ) -> Result<Vec<u8>, Refusal> {
        let mut guard = self.0.borrow_mut();
        let r = &mut guard.bytes;
        let before = r.len();
        r.push(tag);
        r.extend(id.to_le_bytes());
        r.extend(at.to_le_bytes());
        r.extend(u32::try_from(n).unwrap().to_le_bytes());
        r.extend(data);
        let capacity = match tag {
            2 | 18 => n.saturating_add(1),
            15 | 16 => r.len(),
            _ => 64,
        };
        let mut dst = vec![0; capacity];
        loop {
            let size = kcuts::sf_driver(r, &mut dst).unwrap();
            assert_ne!(size, u32::MAX);
            if size as usize <= dst.len() {
                dst.truncate(size as usize);
                break;
            }
            dst.resize(size as usize, 0);
        }
        if !keep {
            r.truncate(before)
        }
        let status = dst.remove(0);
        match status {
            0 => Ok(dst),
            1 => Err(Refusal::NotFound),
            2 => Err(Refusal::ShortRead),
            3 => Err(Refusal::NoSpace),
            4 => Err(Refusal::Host("file number already used".into())),
            5 => Err(guard.fault.clone().unwrap()),
            _ => unreachable!(),
        }
    }
    pub fn from_image(image: Image) -> Self {
        let files = Self::default();
        for (id, b) in image {
            files.request(9, id, 0, b.len(), &b, true).unwrap();
        }
        files
    }
    pub fn create(&self, id: u32) -> Result<(), Refusal> {
        self.request(6, id, 0, 0, &[], true).map(drop)
    }
    pub fn remove(&self, id: u32) -> Result<(), Refusal> {
        self.request(7, id, 0, 0, &[], true).map(drop)
    }
    pub fn crash(&self) -> Crash {
        decode_crash(&mut self.request(16, 0, 0, 0, &[], false).unwrap().as_slice())
    }
    pub fn fail_at(&self, call: usize, refusal: Refusal) {
        let code = match refusal {
            Refusal::NotFound => 1,
            Refusal::ShortRead => 2,
            Refusal::NoSpace => 3,
            _ => 5,
        };
        self.0.borrow_mut().fault = Some(refusal);
        self.request(8, 0, call as u64, code, &[], true).unwrap();
    }
    pub(super) fn bytes(&self, id: u32, range: std::ops::Range<usize>) -> Option<Vec<u8>> {
        self.request(
            18,
            id,
            range.start as u64,
            range.end.checked_sub(range.start)?,
            &[],
            false,
        )
        .ok()
    }
    pub(super) fn edits(&self) -> usize {
        let b = self.request(17, 0, 0, 0, &[], false).unwrap();
        u64::from_le_bytes(b[..8].try_into().unwrap()) as usize
    }
    pub(super) fn refuse_next(&self, kind: Call) {
        self.request(14, call_tag(kind), 0, 0, &[], true).unwrap();
    }
    pub(super) fn refusal_pending(&self) -> bool {
        self.request(17, 0, 0, 0, &[], false).unwrap()[8] != 0
    }
    pub(super) fn take_trace(&self, reads: bool) -> Vec<(usize, Option<Call>, Crash)> {
        let data = self.request(15, reads.into(), 0, 0, &[], true).unwrap();
        let mut b = data.as_slice();
        let mut points = Vec::new();
        while !b.is_empty() {
            let call = u64::from_le_bytes(b[..8].try_into().unwrap()) as usize;
            let kind = match b[8] {
                0 => None,
                3 => Some(Call::Write),
                4 => Some(Call::Truncate),
                5 => Some(Call::Flush),
                6 => Some(Call::InsideFlush),
                _ => unreachable!(),
            };
            b = &b[9..];
            points.push((call, kind, decode_crash(&mut b)));
        }
        points
    }
}
impl FileInventory for Files {
    fn present(&self) -> Vec<u32> {
        let bytes = self.request(10, 0, 0, 0, &[], false).unwrap();
        let mut b = bytes.as_slice();
        (0..num(&mut b)).map(|_| num(&mut b)).collect()
    }
}
impl FileLayer for Files {
    fn len(&mut self, id: u32) -> Result<u64, Refusal> {
        self.request(1, id, 0, 0, &[], true)
            .map(|b| u64::from_le_bytes(b.try_into().unwrap()))
    }
    fn read(&mut self, id: u32, at: u64, dst: &mut [u8]) -> Result<(), Refusal> {
        self.request(2, id, at, dst.len(), &[], true)
            .map(|v| dst.copy_from_slice(&v))
    }
    fn write(&mut self, id: u32, at: u64, b: &[u8]) -> Result<(), Refusal> {
        self.request(3, id, at, b.len(), b, true).map(drop)
    }
    fn truncate(&mut self, id: u32, len: u64) -> Result<(), Refusal> {
        self.request(4, id, len, 0, &[], true).map(drop)
    }
    fn flush(&mut self, id: u32) -> Result<(), Refusal> {
        self.request(5, id, 0, 0, &[], true).map(drop)
    }
}
