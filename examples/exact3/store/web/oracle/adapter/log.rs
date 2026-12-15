use crate::k;

fn project(s: &[u64]) -> Log {
    Log {
        end: s[0],
        record_bytes: s[1],
        number: s[2],
        through: s[3],
        previous: s[4] as u32,
    }
}

fn open_head(
    files: &mut impl FileLayer,
    file: u32,
    reserved: bool,
) -> Result<Option<Head>, Refusal> {
    let mut state = [0; 10];
    let mut page = [0; PAGE];
    let mut op = k::sw_log_head(&mut state, 0, 0, 0, &[], reserved).unwrap();
    let mut err = None;
    loop {
        let n = state[7] as usize;
        let token = state[6];
        let reply = match op {
            0 => {
                return Ok(Some(Head {
                    epoch: state[0],
                    first: state[1],
                    previous: state[2] as u32,
                    extent: state[3],
                }))
            }
            1 => files.len(file),
            2 => files.read(file, 0, &mut page[..n]).map(|_| 0),
            10 => return Ok(None),
            11 => return Err(Refusal::Busy),
            256..=269 => return Err(file_error(err.unwrap())),
            other => return Err(k::outcome(other).unwrap_err()),
        };
        let (status, len) = match reply {
            Ok(len) => (0, len),
            Err(e) => {
                let status = crate::manifest::io_status(&e);
                err = Some(e);
                (status, 0)
            }
        };
        op = k::sw_log_head(&mut state, token, status, len, &page[..n], reserved).unwrap();
    }
}

fn new_log(files: &mut impl FileLayer, file: u32, epoch: u64, number: u64) -> Result<Log, Refusal> {
    let mut state = [0; 10];
    let mut page = [0; PAGE];
    let mut err = None;
    let mut status = 0;
    loop {
        let token = state[6];
        let op = k::sw_log_initialize(&mut state, token, status, epoch, number, &mut page).unwrap();
        let reply = match op {
            0 => return Ok(project(&state)),
            3 => crate::write_span!(
                Write,
                state[7] as usize,
                files.write(file, 0, &page[..state[7] as usize])
            ),
            4 => crate::write_span!(Sync, 0, files.flush(file)),
            6 => return Err(Refusal::Full),
            256..=269 => return Err(file_error(err.unwrap())),
            _ => unreachable!(),
        };
        if let Err(e) = reply {
            status = crate::manifest::io_status(&e);
            err = Some(e);
        }
    }
}

fn certify(
    files: &mut impl FileLayer,
    file: u32,
    extent: u64,
    keep: u64,
    log: Log,
    rule: u32,
) -> Result<Option<Log>, OpenFailure> {
    let mut s = [
        log.end,
        log.record_bytes,
        log.number,
        log.through,
        log.previous.into(),
        0,
        0,
        0,
        0,
        0,
    ];
    let mut err = None;
    let mut status = 0;
    loop {
        let token = s[6];
        let op = k::sw_log_repair(&mut s, token, status, extent, keep, rule).unwrap();
        let reply = match op {
            0 => return Ok(Some(project(&s))),
            4 => files.flush(file),
            5 => files.truncate(file, s[7]),
            6 => return Err(Refusal::Full.into()),
            7 => files.truncate(file, s[7]),
            10 => return Ok(None),
            256..=269 => {
                return Err(OpenFailure {
                    refusal: file_error(err.unwrap()),
                    during_repair: true,
                })
            }
            _ => unreachable!(),
        };
        if let Err(e) = reply {
            status = crate::manifest::io_status(&e);
            err = Some(e);
        }
    }
}

fn sized(batch: &Batch) -> (u64, u64) {
    let mut f = [0; 2];
    assert!(k::sw_measure(&mut f, true, 0, 0).unwrap());
    for (key, value) in batch.entries() {
        assert!(k::sw_measure(
            &mut f,
            false,
            key.len() as u32,
            value.map_or(0, |v| v.len() as u32)
        )
        .unwrap());
    }
    (f[0], f[1])
}

fn encoded(batch: &Batch, log: &Log, number: u64) -> (Vec<u8>, u32, u64) {
    let total = measure(batch).0;
    let mut dst = vec![0; framed_length(log.end, total as usize)];
    let mut f = [0; 3];
    assert!(k::sw_frame_begin(
        &mut f,
        &mut dst,
        log.end,
        total,
        number,
        log.through,
        log.previous
    )
    .unwrap());
    for (key, value) in batch.entries() {
        assert!(k::sw_frame_entry(
            &mut f,
            &mut dst,
            key,
            value.unwrap_or_default(),
            value.is_none()
        )
        .unwrap());
    }
    assert!(k::sw_frame_end(&mut f, &mut dst).unwrap());
    (dst, f[2], total)
}
