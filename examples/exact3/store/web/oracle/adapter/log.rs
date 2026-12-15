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
fn scan_log(
    files: &mut impl FileLayer,
    file: u32,
    head: &Head,
    #[cfg(test)] defect: super::checks::Defect,
) -> Result<(Log, Rows, u64), Refusal> {
    let mut s = [0u64; 43];
    s[2] = head.first;
    s[4] = head.previous.into();
    s[14] = head.extent;
    let mut rows = Rows::default();
    let mut tables = Vec::new();
    #[cfg(test)]
    {
        use super::checks::Defect;
        s[36] = match defect {
            Defect::ReplayByUnit => 1,
            Defect::Checksum => 2,
            Defect::DropLastEdit => 3,
            Defect::ReplayTwice => 4,
            _ => 0,
        };
        if let Defect::Rows(seed) = defect {
            rows.seeded = seed;
        }
        if defect == Defect::EagerTables {
            tables.resize(4096, 0);
            assert!(k::sw_wide_new(&mut tables).unwrap());
        }
    }
    let mut fields = [0; 28];
    let mut bytes = Vec::new();
    let mut status = 0;
    let mut reason = None;
    loop {
        let token = s[6];
        let op = k::sw_log_validate(&mut s, token, status, &bytes, &mut fields, &tables).unwrap();
        match op {
            1 => {
                let (cap, off, n) = (s[9] as usize, s[10] as usize, s[11] as usize);
                if cap > bytes.len() {
                    let mut next = Vec::new();
                    if next.try_reserve_exact(cap).is_err() {
                        status = 13;
                        continue;
                    }
                    next.resize(cap, 0);
                    next[..n].copy_from_slice(&bytes[off..off + n]);
                    bytes = next;
                } else {
                    bytes.copy_within(off..off + n, 0);
                }
                if let Err(e) = files.read(file, s[12], &mut bytes[n..n + s[13] as usize]) {
                    status = crate::manifest::io_status(&e);
                    reason = Some(e);
                }
            }
            2 => {
                let key = s[29] as usize;
                let value = (s[30] != u32::MAX as u64).then_some(s[30] as usize);
                let size = s[31] as usize;
                #[cfg(test)]
                if defect == super::checks::Defect::ReplayPerEntry {
                    std::hint::black_box(vec![0u8; key]);
                }
                let index = rows.room(size);
                let buffer = &mut rows.buffers[index];
                let pos = buffer.len();
                buffer.resize(pos + size, 0);
                if !k::sw_log_row(&s, &bytes, &mut buffer[pos..]).unwrap() {
                    status = 12;
                    continue;
                }
                #[cfg(test)]
                if defect == super::checks::Defect::ReplayTwice {
                    std::hint::black_box(buffer[pos..].to_vec());
                }
                rows.gather(index, key, value);
            }
            3 => {
                tables.resize(4096, 0);
                assert!(k::sw_wide_new(&mut tables).unwrap());
            }
            4 => {
                #[cfg(test)]
                if defect == super::checks::Defect::ReplayKeepsLog {
                    rows.buffers.push(vec![0; head.extent as usize]);
                }
                rows.count(COPIED, s[33] as usize);
                rows.count(CHECKSUMMED, s[34] as usize);
                rows.count(CARRIED, s[35] as usize);
                rows.order();
                return Ok((project(&s), rows, s[5]));
            }
            6 => return Err(Refusal::Full),
            256..=269 => return Err(file_error(reason.unwrap())),
            other => return Err(k::outcome(other).unwrap_err()),
        }
    }
}
