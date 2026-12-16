// Intercept only the underlying effects of checked_header. The next
// unanswered request (including its byte offset) is the differential
// result. The tape starts after the provider has decoded a header.
mod header {
    use std::cell::RefCell;
    use std::path::Path;
    type Refusal = u8;
    const UNIT: usize = UNIT_FROM_WEB;
    #[derive(Default)]
    struct Tape {
        words: Vec<u8>,
        cursor: usize,
        pending: Option<u64>,
    }
    thread_local! { static TAPE: RefCell<Tape> = RefCell::default(); }
    mod names {
        pub enum Op { Open, Read(usize) }
        pub fn tally(_: &std::path::Path, op: Op) {
            if let Op::Read(n) = op { assert!(n <= 16); }
        }
    }
    fn host_error(n: u8) -> u8 { n }
    fn absent(n: &u8) -> bool { *n == 1 }
    struct File;
    impl File {
        fn open(_: &Path) -> Result<Self,u8> {
            TAPE.with_borrow_mut(|t| match t.words.first() {
                None => { t.pending = Some(2); Err(2) }
                Some(0) => { t.cursor = 1; Ok(Self) }
                Some(n) => Err(*n),
            })
        }
        fn read_at(&self, buf: &mut [u8], at: u64) -> Result<usize,u8> {
            TAPE.with_borrow_mut(|t| {
                let Some(bytes) = t.words.get(t.cursor..t.cursor+4) else {
                    t.pending = Some(65539 + at);
                    return Err(2);
                };
                t.cursor += 4;
                if u32::from_le_bytes(bytes.try_into().unwrap()) == 65537 { return Err(2); }
                buf[..4].copy_from_slice(bytes);
                Ok(16)
            })
        }
    }
    fn header_version(bytes: &[u8]) -> Option<u16> {
        u16::try_from(u32::from_le_bytes(bytes[..4].try_into().unwrap())).ok()
    }
    ORIGINAL
    pub fn run(native: bool, slots: u64, replies: &[u8]) -> u64 {
        TAPE.set(Tape { words: replies.to_vec(), ..Default::default() });
        let path = Path::new("slots");
        let result = if native {
            checked_header(path, slots, |v| (2..=4).contains(&v))
        } else {
            checked_header(path, slots, |_| true)
        };
        TAPE.with_borrow(|t| t.pending.unwrap_or(match result {
            Ok(None) => 0,
            Err(_) => 1,
            Ok(Some(v)) => 3 + u64::from(v),
        }))
    }
}
