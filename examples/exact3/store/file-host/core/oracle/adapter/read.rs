// Keep the file handle local to the requested open/close pair. A read
// yields exactly one result, including interruption or a short transfer.
fn fh_stream(path: &Path, op: u32) -> io::Result<Vec<u8>> {
    use std::io::Read;
    let req = fh_k::FhIo {
        op,
        ..Default::default()
    };
    let mut fd: Option<File> = None;
    let mut bytes = Vec::new();
    let mut log = Vec::new();
    let mut error = None;
    loop {
        let next = fh_k::fh_read_step(&req, &log, &bytes).unwrap();
        assert_eq!(next.index as usize, log.len() / 6);
        let result = match next.op {
            0 => {
                assert!(fd.is_none());
                if next.flags == 8 {
                    return Err(io::ErrorKind::FileTooLarge.into());
                }
                if next.flags == 2 {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "failed to fill whole buffer",
                    ));
                }
                if next.flags != 0 {
                    return Err(error.expect("bad file read history"));
                }
                bytes.truncate(next.a as usize);
                return Ok(bytes);
            }
            1 => {
                bytes.resize(next.a as usize, 0);
                continue;
            }
            2 => {
                assert_eq!(next.flags, 0);
                assert!(fd.is_none());
                File::open(path).map(|f| {
                    fd = Some(f);
                    1
                })
            }
            12 => {
                assert_eq!(next.handle, 1);
                fd.as_mut()
                    .unwrap()
                    .read(&mut bytes[next.a as usize..(next.a + next.b) as usize])
            }
            3 => {
                assert_eq!(next.handle, 1);
                drop(fd.take().unwrap());
                Ok(0)
            }
            _ => panic!("bad file read effect"),
        };
        let (n, errno) = match result {
            Ok(n) => (n as u64, 0),
            Err(e) => {
                let code = e.raw_os_error().unwrap_or(5);
                error = Some(e);
                (u64::MAX, code as u64)
            }
        };
        log.extend([n, errno, 0, 0, 0, 0]);
    }
}

pub(super) fn read_whole(path: &Path) -> io::Result<Vec<u8>> {
    let b = fh_stream(path, 104);
    tally(path, Op::Open);
    tally(path, Op::Length);
    tally(path, Op::Read(b.as_ref().map_or(0, Vec::len)));
    b
}

pub(super) fn random_bits() -> io::Result<u128> {
    let source = Path::new("/dev/urandom");
    let b = fh_stream(source, 105)?;
    tally(source, Op::Open);
    tally(source, Op::Read(b.len()));
    Ok(u128::from_le_bytes(b.try_into().unwrap()))
}
