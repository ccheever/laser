fn typed(key: &[Step], raw: Value) -> Result<String, Trap> {
    let (tag, bits) = match &raw {
        Value::Number(n) => (0, n.to_bits()),
        Value::Bool(b) => (1, *b as u64),
        v if v.is_str() => (2, 0),
        _ => (3, 0),
    };
    let mut small = [0u8; 340];
    let mut long = Vec::new();
    let size = extent(raw.text_len(), 1, 2)? as usize;
    let buf = if size <= small.len() {
        &mut small[..]
    } else {
        long.resize(size, 0);
        &mut long[..]
    };
    let pc = key.last().map_or(0, |s| s.pc);
    match regions_k::ffi::cr_typed(tag, bits, raw.text().as_bytes(), buf).unwrap() {
        -2 => Err(Trap::NonFiniteKey { pc }),
        -1 => Err(Trap::TypeMismatch {
            pc,
            op: Opcode::Return,
        }),
        len => {
            assert!(len >= 0);
            Ok(core::str::from_utf8(&buf[..len as usize])
                .unwrap()
                .to_owned())
        }
    }
}

struct Counts {
    pool: Vec<u8>,
    table: Vec<u64>,
}

impl Counts {
    fn new(count: usize) -> Self {
        Self {
            pool: Vec::new(),
            table: vec![0; extent(count, 4, 0).expect("key table exceeds K capacity") as usize],
        }
    }

    fn add(&mut self, key: &str, kept: bool, out: &mut [u8]) -> usize {
        let at = count32(self.pool.len()).expect("key pool exceeds K capacity");
        extent(key.len(), 1, at).expect("key pool exceeds K capacity");
        self.pool.extend_from_slice(key.as_bytes());
        let size = regions_k::ffi::cr_numbered(&self.pool, at, kept, cfg!(debug_assertions), &mut self.table, out).unwrap();
        if size == -4 { panic!("attempt to add with overflow") }
        usize::try_from(size).expect("invalid numbered key projection")
    }
}

fn numbered(text: String, repeats: &mut Counts) -> String {
    let size = extent(text.len(), 1, 22).expect("key exceeds K capacity");
    let mut out = vec![0; size as usize];
    let len = repeats.add(&text, false, &mut out);
    out.truncate(len);
    String::from_utf8(out).unwrap()
}

fn extent(count: usize, stride: u32, extra: u32) -> Result<u32, Trap> {
    let n = regions_k::ffi::cr_extent(count as u64, stride, extra).unwrap();
    u32::try_from(n).map_err(|_| Trap::ValueTooLarge { pc: 0 })
}

fn count32(count: usize) -> Result<u32, Trap> {
    extent(count, 1, 0)
}
