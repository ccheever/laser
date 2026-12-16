#[link(name = "sapi", kind = "static")]
extern "C" {
    fn laser_sapi_check(k: Input<u8>, status: &mut u32) -> u32;
    fn laser_sapi_add(
        meta: Loan<u64>,
        data: Loan<u8>,
        key: Input<u8>,
        v: Input<u8>,
        deleted: bool,
        status: &mut u32,
    ) -> u32;
    fn laser_sapi_offsets(data: Input<u8>, pos: u32, row: Loan<u32>, ok: &mut bool) -> u32;
    fn laser_sapi_bounds(
        a: u32,
        b: u32,
        n: u32,
        x: Input<u8>,
        y: Input<u8>,
        empty: bool,
        meta: Loan<u64>,
        status: &mut u32,
    ) -> u32;
    fn laser_sapi_empty(keys: Input<u8>, dst: Loan<u8>, meta: Loan<u64>, status: &mut u32) -> u32;
    fn laser_sapi_format(
        status: u32,
        detail: u64,
        recorded: u64,
        msg: Input<u8>,
        dst: Loan<u8>,
        len: &mut u32,
    ) -> u32;
    fn laser_sapi_default_durable(ok: &mut bool) -> u32;
}
fn default_durable() -> bool {
    let mut b = false;
    assert_eq!(unsafe { laser_sapi_default_durable(&mut b) }, 0);
    b
}
fn check(status: u32, n: u64) -> Result<(), Refusal> {
    match status {
        0 => Ok(()),
        1 => Err(Refusal::KeyOutOfBounds { bytes: n as usize }),
        2 => Err(Refusal::ReservedKey),
        3 => Err(Refusal::BatchOutOfBounds),
        6 => Err(Refusal::Full),
        _ => unreachable!(),
    }
}
fn display(
    f: &mut fmt::Formatter<'_>,
    status: u32,
    detail: u64,
    recorded: u64,
    msg: &str,
) -> fmt::Result {
    if msg.len() > u32::MAX as usize - 128 {
        return Err(fmt::Error);
    }
    let mut bytes = vec![0; 128 + msg.len()];
    let mut n = 0;
    assert_eq!(
        unsafe {
            laser_sapi_format(
                status,
                detail,
                recorded,
                input(msg.as_bytes()),
                loan(&mut bytes),
                &mut n,
            )
        },
        0
    );
    f.write_str(std::str::from_utf8(&bytes[..n as usize]).unwrap())
}
impl fmt::Display for StoreKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        display(f, 0, *self as u64, 0, "")
    }
}
impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use Refusal::*;
        let (tag, a, b, msg) = match self {
            KeyOutOfBounds { bytes } => (1, *bytes as u64, 0, ""),
            ReservedKey => (2, 0, 0, ""),
            BatchOutOfBounds => (3, 0, 0, ""),
            Superseded {
                requested,
                recorded,
            } => (4, *requested, *recorded, ""),
            Busy => (5, 0, 0, ""),
            Full => (6, 0, 0, ""),
            HostFailure(s) => (7, 0, 0, s.as_str()),
            AccessDenied(s) => (8, 0, 0, s.as_str()),
            NotAByteStore => (9, 0, 0, ""),
            UnsupportedFormat { version } => (10, *version as u64, 0, ""),
            DifferentStoreKind { found } => (11, *found as u64, 0, ""),
            DifferentPartition => (12, 0, 0, ""),
            CannotRecover(s) => (13, 0, 0, s.as_str()),
        };
        display(f, tag, a, b, msg)
    }
}
pub fn validate_key(key: &[u8]) -> Result<(), Refusal> {
    if key.len() > u32::MAX as usize {
        return Err(Refusal::KeyOutOfBounds { bytes: key.len() });
    }
    let mut s = 0;
    assert_eq!(unsafe { laser_sapi_check(input(key), &mut s) }, 0);
    check(s, key.len() as u64)
}
#[derive(Clone, Default, Eq, PartialEq)]
pub struct Batch(Frozen);
// Stream the ordered K iterator into Rust's formatter, including pretty
// and hexadecimal flags. Never format the arena handle.
impl fmt::Debug for Batch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        struct Entries<'a>(&'a Batch);
        impl fmt::Debug for Entries<'_> {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.debug_map().entries(self.0.entries()).finish()
            }
        }
        f.debug_tuple("Batch").field(&Entries(self)).finish()
    }
}
#[derive(Clone, Default)]
struct Frozen(std::sync::Arc<Backing>, usize);
impl PartialEq for Frozen {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}
impl Eq for Frozen {}
impl std::ops::Deref for Frozen {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0.bytes()[..self.1]
    }
}
impl Batch {
    pub fn new(ops: impl IntoIterator<Item = Operation>) -> Result<Self, Refusal> {
        let mut owner = Backing::default();
        let mut meta = [0; 3];
        for op in ops {
            let (k, v, d) = match op {
                Operation::Put(k, v) => (k, v, false),
                Operation::Delete(k) => (k, Vec::new(), true),
            };
            if v.len() > u32::MAX as usize {
                validate_key(&k)?;
            }
            if let Err(code) = owner.prepare(&meta, 0, k.len(), v.len()) {
                check(code, k.len() as u64)?;
            }
            let mut s = 0;
            assert_eq!(
                unsafe {
                    laser_sapi_add(
                        loan(&mut meta),
                        loan(owner.loans().0),
                        input(&k),
                        input(&v),
                        d,
                        &mut s,
                    )
                },
                0
            );
            check(s, meta[2])?;
        }
        Ok(Self(Frozen(std::sync::Arc::new(owner), meta[0] as usize)))
    }
    pub fn entries(&self) -> impl Iterator<Item = (&[u8], Option<&[u8]>)> {
        let mut pos = 0;
        std::iter::from_fn(move || {
            let mut row = [0; 4];
            let mut ok = false;
            assert_eq!(
                unsafe { laser_sapi_offsets(input(&self.0), pos, loan(&mut row), &mut ok) },
                0
            );
            if !ok {
                return None;
            }
            pos = row[2];
            let [k, v, end, d] = row.map(|x| x as usize);
            Some((&self.0[k..v], (d == 0).then_some(&self.0[v..end])))
        })
    }
}
fn endpoint(b: Bound<&[u8]>) -> (u32, &[u8]) {
    match b {
        Bound::Unbounded => (0, &[]),
        Bound::Included(k) => (1, k),
        Bound::Excluded(k) => (2, k),
    }
}
impl Range<'_> {
    fn inspect(self, empty: bool) -> Result<bool, Refusal> {
        let (a, x) = endpoint(self.lo);
        let (b, y) = endpoint(self.hi);
        if x.len() > u32::MAX as usize || y.len() > u32::MAX as usize {
            validate_key(x)?;
            validate_key(y)?;
        }
        let mut meta = [0];
        let mut status = 0;
        assert_eq!(
            unsafe {
                laser_sapi_bounds(
                    a,
                    b,
                    self.limit.try_into().unwrap_or(u32::MAX),
                    input(x),
                    input(y),
                    empty,
                    loan(&mut meta),
                    &mut status,
                )
            },
            0
        );
        check(status, meta[0])?;
        Ok(meta[0] != 0)
    }
    pub fn has_entries(self) -> Result<bool, Refusal> {
        self.inspect(false)
    }
}
impl StoreRead for EmptyStore {
    fn read(&self, key: &[u8]) -> Result<Option<Value>, Refusal> {
        self.read_many(&[key]).map(|mut r| r.pop().unwrap())
    }
    fn read_many(&self, keys: &[&[u8]]) -> Result<Vec<Option<Value>>, Refusal> {
        let mut bytes = Vec::new();
        for k in keys {
            if bytes.len() as u64 + 4 + k.len() as u64 > u32::MAX as u64 {
                validate_key(k)?;
                return Err(Refusal::Full);
            }
            bytes.extend((k.len() as u32).to_le_bytes());
            bytes.extend(*k);
        }
        let mut dst = vec![0; 4 * keys.len()];
        let mut meta = [0];
        let mut s = 0;
        assert_eq!(
            unsafe { laser_sapi_empty(input(&bytes), loan(&mut dst), loan(&mut meta), &mut s) },
            0
        );
        check(s, meta[0])?;
        Ok(dst
            .chunks_exact(4)
            .map(|b| {
                assert_eq!(b, [255; 4]);
                None
            })
            .collect())
    }
    fn visit(&self, r: Range<'_>, _: &mut dyn FnMut(&[u8], &[u8]) -> bool) -> Result<(), Refusal> {
        r.inspect(true).map(|_| ())
    }
}
