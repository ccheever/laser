// Model only the host's Read implementation. Use Rust's read_to_end and
// read_exact to decide continuation, partial progress and refusal.
#[test]
fn fh_core_reads() {
    use std::io::{Read, Write};
    struct Source {
        steps: [usize; 3],
        calls: Vec<(usize, i32)>,
        cursor: usize,
    }
    impl Read for Source {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            assert!(!b.is_empty());
            let action = self.steps.get(self.calls.len()).copied().unwrap_or(0);
            let (n, e) = match action {
                0 => (0, 0),
                1 => (0, 4),
                2 => (0, 2),
                3 => (0, 13),
                4 => (0, 28),
                5 => (1, 0),
                6 => (7.min(b.len()), 0),
                _ => (16.min(b.len()), 0),
            };
            self.calls.push((n, e));
            if e != 0 {
                return Err(io::Error::from_raw_os_error(e));
            }
            for byte in &mut b[..n] {
                *byte = self.cursor as u8;
                self.cursor += 1;
            }
            Ok(n)
        }
    }
    let mut out = fs::File::create(std::env::var_os("FH_READ_TRACE").unwrap()).unwrap();
    for op in [104, 105] {
        for i in 0..512 {
            let mut src = Source {
                steps: [i % 8, (i / 8) % 8, i / 64],
                calls: vec![],
                cursor: 0,
            };
            let mut b = Vec::new();
            let result = if op == 104 {
                src.read_to_end(&mut b).map(drop)
            } else {
                b.resize(16, 0);
                src.read_exact(&mut b)
            };
            let code = match result {
                Ok(()) => 0,
                Err(e) => match e.kind() {
                    io::ErrorKind::NotFound => 1,
                    io::ErrorKind::UnexpectedEof => 2,
                    io::ErrorKind::StorageFull => 3,
                    io::ErrorKind::PermissionDenied => 5,
                    _ => panic!("{e}"),
                },
            };
            assert!(src.calls.len() <= 4);
            write!(out, "stream {op} {code} {} {}", src.calls.len(), src.cursor).unwrap();
            src.calls.resize(4, (0, 0));
            for (n, e) in src.calls {
                write!(out, " {n} {e}").unwrap();
            }
            writeln!(out).unwrap();
        }
    }
}
