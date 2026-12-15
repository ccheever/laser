use col_boundary as k;
struct Slice {
    cursor: Cursor,
    deletes: Vec<Vec<u8>>,
    complete: bool,
    overflow: Option<(usize, Cursor)>,
}
impl Slice {
    fn plan(
        store: &impl Store,
        c: &Collection<'_>,
        generation: u64,
        job: &Job,
    ) -> Result<Self, Refusal> {
        let spec = crate::storage::spec(c);
        let mut heap = vec![0; 1024 + spec.len() * 4];
        let mut h = [0; 31];
        let raw = job.encode()?;
        let width = raw.len().max(1024);
        let mut cursor = vec![0; width * 6];
        let mut log = vec![0; 4096];
        let mut family = vec![0; width + 19];
        let mut a = vec![0; 2 * width + 19];
        let mut b = a.clone();
        let s = &job.span;
        if !k::col_reap_init(&mut h, &mut cursor, c.id, generation, job.pressured, &raw).unwrap() {
            return Err(Refusal::DamagedStore);
        }
        loop {
            let request = k::col_reap_next(
                &mut h,
                &mut cursor,
                &mut log,
                &s.prefix,
                &s.lo,
                &s.hi,
                &mut family,
                &mut a,
                &mut b,
            )
            .unwrap();
            let lower = &a[..h[19] as usize];
            let upper = &b[..h[20] as usize];
            let lo = match request {
                1 | 3 | 5 => Bound::Included(lower),
                2 | 4 => Bound::Excluded(lower),
                6 => break,
                7 => {
                    log.resize(log.len() * 2, 0);
                    continue;
                }
                _ => return Err(Refusal::DamagedStore),
            };
            let prefix = &family[..h[18] as usize];
            store
                .range(
                    Range {
                        lo,
                        hi: Bound::Excluded(upper),
                        limit: h[21] as usize,
                        reverse: false,
                    },
                    &mut |key, value| loop {
                        match k::col_reap_visit(
                            &mut h,
                            &mut cursor,
                            &mut log,
                            &spec,
                            prefix,
                            key,
                            value,
                            &mut heap,
                        )
                        .unwrap()
                        {
                            0 => return true,
                            7 => log.resize(log.len() * 2, 0),
                            _ => return false,
                        }
                    },
                )
                .map_err(store_refusal)?;
        }
        let mut deletes = Vec::with_capacity(h[2] as usize);
        let mut pair = [0; 2];
        while k::col_reap_emit(&mut h, &log, &mut pair).unwrap() {
            deletes.push(log[pair[0] as usize..][..pair[1] as usize].to_vec())
        }
        let decode = |fallback| -> Result<Cursor, Refusal> {
            let mut bytes = vec![0; 6 * width + 64];
            let n = k::col_reap_save(&h, &cursor, &s.prefix, &s.lo, &s.hi, fallback, &mut bytes)
                .unwrap();
            Ok(Job::decode(&bytes[..n as usize], generation)?.cursor)
        };
        Ok(Self {
            cursor: decode(false)?,
            deletes,
            complete: h[6] != 0,
            overflow: if h[5] != 0 {
                Some((h[5] as usize - 1, decode(true)?))
            } else {
                None
            },
        })
    }
}
