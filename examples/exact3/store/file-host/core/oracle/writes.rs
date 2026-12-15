// Exercise the standard FileExt::write_all_at used by Names::write.
// Only write_at is supplied by the fake host. Rust chooses every retry.
#[test]
fn fh_core_writes() {
    use std::cell::RefCell;
    use std::io::{Error, ErrorKind, Write};
    struct Sink {
        steps: [u8; 3],
        calls: RefCell<Vec<(u64, usize, u64, u64)>>,
    }
    impl FileExt for Sink {
        fn read_at(&self, _: &mut [u8], _: u64) -> io::Result<usize> {
            unreachable!()
        }
        fn write_at(&self, bytes: &[u8], at: u64) -> io::Result<usize> {
            let mut log = self.calls.borrow_mut();
            let step = self.steps.get(log.len()).copied().unwrap_or(6);
            let (count, error) = match step {
                0 => (0, 0),
                1 => (0, 4),
                2 => (0, 13),
                3 => (0, 28),
                4 => (1, 0),
                5 => (2.min(bytes.len()), 0),
                _ => (bytes.len(), 0),
            };
            log.push((at, bytes.len(), count as u64, error));
            if error != 0 {
                Err(Error::from_raw_os_error(error as i32))
            } else {
                Ok(count)
            }
        }
    }
    let mut out = fs::File::create(std::env::var_os("FH_WRITE_TRACE").unwrap()).unwrap();
    for length in [0, 1, 2, 3, 8] {
        for i in 0..343 {
            let steps = [(i % 7) as u8, ((i / 7) % 7) as u8, (i / 49) as u8];
            let sink = Sink {
                steps,
                calls: RefCell::new(Vec::new()),
            };
            let start = [0, 1, 511, 4_294_967_297][i % 4];
            let status = match sink.write_all_at(&b"abcdefgh"[..length], start) {
                Ok(()) => 0,
                Err(e) => match e.kind() {
                    ErrorKind::WriteZero => 4,
                    ErrorKind::PermissionDenied => 5,
                    ErrorKind::StorageFull => 3,
                    _ => panic!("{e}"),
                },
            };
            let mut calls = sink.calls.into_inner();
            write!(out, "transfer {start} {length} {status} {}", calls.len()).unwrap();
            assert!(calls.len() <= 4);
            calls.resize(4, (0, 0, 0, 0));
            for (at, len, n, err) in calls {
                write!(out, " {at} {len} {n} {err}").unwrap();
            }
            writeln!(out).unwrap();
        }
    }
}
