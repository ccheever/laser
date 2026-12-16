use std::io::{self, ErrorKind, Write};
#[derive(Debug, Default, PartialEq, Eq)]
struct Stream {
    mode: u32,
    data: Vec<u8>,
    writes: usize,
    flushes: usize,
}
impl Write for Stream {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.writes += 1;
        match self.mode {
            1 => return Err(ErrorKind::BrokenPipe.into()),
            2 => return Err(ErrorKind::StorageFull.into()),
            3 if self.writes < 3 => return Err(ErrorKind::Interrupted.into()),
            4 => return Ok(0),
            5 if self.writes > 1 => return Err(io::Error::other("write fail")),
            _ => {}
        }
        let n = match self.mode {
            3 | 5 | 6 => 7.min(bytes.len()),
            _ => bytes.len(),
        };
        self.data.extend_from_slice(&bytes[..n]);
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.flushes += 1;
        match self.mode {
            7 => Err(ErrorKind::BrokenPipe.into()),
            8 => Err(ErrorKind::Interrupted.into()),
            9 => Err(io::Error::other("flush fail")),
            _ => Ok(()),
        }
    }
}
pub fn check() {
    let mut n = 0;
    for row in [0, 7, 31, 63] {
        let envelope = super::case(row);
        for json in [false, true] {
            for a in 0..10 {
                for b in 0..10 {
                    let run = |adapter: bool| {
                        let mut out = Stream {
                            mode: a,
                            ..Stream::default()
                        };
                        let mut err = Stream {
                            mode: b,
                            ..Stream::default()
                        };
                        let code = if adapter {
                            super::emit::emit(&envelope, json, &mut out, &mut err)
                        } else {
                            exact_cli::emit(&envelope, json, &mut out, &mut err)
                        };
                        (code, out, err)
                    };
                    let expected = run(false);
                    let actual = run(true);
                    assert_eq!(actual, expected, "row {row}, json {json}, modes {a} {b}");
                    n += 1;
                }
            }
        }
    }
    assert_eq!(n, 800);
}
