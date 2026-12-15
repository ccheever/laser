use crate::k;

fn run_indices(m: Manifest) -> impl Iterator<Item = run::File> {
    let mask = m
        .runs
        .iter()
        .enumerate()
        .fold(0, |mask, (i, r)| mask | ((r.is_some() as u32) << i));
    let mut indices = [0; FORMAT_RUNS];
    let n = k::sw_manifest_indices(mask, &mut indices).unwrap();
    indices
        .into_iter()
        .take(n as usize)
        .map(move |i| m.runs[i as usize].unwrap())
}

pub(crate) fn loan(m: Manifest) -> [u64; 28] {
    let mut f = [0; 28];
    f[..6].copy_from_slice(&[
        m.generation,
        m.epoch,
        m.next.into(),
        m.frozen.unwrap_or(0).into(),
        m.log.unwrap_or(0).into(),
        m.first,
    ]);
    for (i, r) in m.runs().enumerate() {
        f[7 + i * 3..10 + i * 3].copy_from_slice(&[r.number.into(), r.length, r.checksum.into()]);
        f[6] += 1;
    }
    f
}

fn result_fields(f: &[u64]) -> Manifest {
    let number = |n: u64| (n != 0).then_some(n as u32);
    let mut runs = [None; FORMAT_RUNS];
    for (item, fields) in runs
        .iter_mut()
        .take(f[6] as usize)
        .zip(f[7..].chunks_exact(3))
    {
        *item = Some(run::File {
            number: fields[0] as u32,
            length: fields[1],
            checksum: fields[2] as u32,
        });
    }
    Manifest {
        generation: f[0],
        epoch: f[1],
        next: f[2] as u32,
        frozen: number(f[3]),
        log: number(f[4]),
        first: f[5],
        runs,
    }
}

pub(crate) fn io_status(error: &FileRefusal) -> u32 {
    match error {
        FileRefusal::NotFound => 1,
        FileRefusal::ShortRead => 2,
        FileRefusal::NoSpace => 3,
        FileRefusal::Host(_) => 4,
        FileRefusal::AccessDenied(_) => 5,
    }
}

fn requests(files: &mut impl FileLayer, rule: u32) -> Result<Option<(u32, Manifest)>, Refusal> {
    let mut state = [0; 64];
    let mut b = [0; MAX_BYTES];
    let mut op = k::sw_manifest_latest(&mut state, 0, 0, 0, &[], rule).unwrap();
    let mut reason = None;
    loop {
        let slot = state[1] as u32;
        let token = state[7];
        let n = state[6] as usize;
        let reply = match op {
            0 => {
                let selected = state[5] as u32;
                return Ok((selected != u32::MAX).then(|| {
                    (
                        selected,
                        result_fields(&state[8 + 28 * selected as usize..]),
                    )
                }));
            }
            1 => files.len(slot),
            2 => crate::write_span!(Read, n, files.read(slot, 0, &mut b[..n])).map(|()| 0),
            256..=269 => return Err(file_error(reason.take().unwrap())),
            _ => return Err(k::outcome(op).unwrap_err()),
        };
        let (status, length) = match reply {
            Ok(n) => (0, n),
            Err(e) => {
                let status = io_status(&e);
                reason = Some(e);
                (status, 0)
            }
        };
        op = k::sw_manifest_latest(&mut state, token, status, length, &b[..n], rule).unwrap();
    }
}
