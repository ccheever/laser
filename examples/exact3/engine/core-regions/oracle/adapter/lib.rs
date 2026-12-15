fn typed(key: &[Step], raw: Value) -> Result<String, Trap> {
    let (tag, bits) = match &raw {
        Value::Number(n) => (0, n.to_bits()),
        Value::Bool(b) => (1, *b as u64),
        v if v.is_str() => (2, 0),
        _ => (3, 0),
    };
    let mut small = [0u8; 340];
    let mut long = Vec::new();
    let buf = if raw.text_len() + 2 <= small.len() {
        &mut small[..]
    } else {
        long.resize(raw.text_len() + 2, 0);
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
            table: vec![0; count * 4],
        }
    }

    fn add(&mut self, key: &str, kept: bool, out: &mut [u8]) -> usize {
        let at = u32::try_from(self.pool.len()).unwrap();
        self.pool.extend_from_slice(key.as_bytes());
        let size = regions_k::ffi::cr_numbered(&self.pool, at, kept, &mut self.table, out).unwrap();
        usize::try_from(size).unwrap()
    }
}

fn counted<'a>(identities: impl Iterator<Item = &'a str>, capacity: usize) -> Counts {
    let mut counts = Counts::new(capacity);
    for key in identities {
        counts.add(key, true, &mut []);
    }
    counts
}

fn numbered(text: String, repeats: &mut Counts) -> String {
    let mut out = vec![0; text.len() + 12];
    let len = repeats.add(&text, false, &mut out);
    out.truncate(len);
    String::from_utf8(out).unwrap()
}
