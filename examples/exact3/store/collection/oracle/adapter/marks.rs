use crate::storage::{spec, RecordLoan, RecordView};
use col_boundary as k;
fn projection(
    c: &Collection<'_>,
    prefix: &[Value],
    cuts: &[&Cut],
    pos: Option<&Position>,
) -> Result<SpanKeys, Refusal> {
    let mut input = RecordLoan::default();
    let position = |v: &Position, l: &mut RecordLoan| {
        l.values(&v.order);
        l.values(&v.key)
    };
    let mode = if let Some(p) = pos {
        position(p, &mut input);
        2
    } else {
        input.values(prefix);
        for cut in cuts {
            match cut {
                Cut::Low => input.meta.push(0),
                Cut::High => input.meta.push(3),
                Cut::Before(p) => {
                    input.meta.push(1);
                    position(p, &mut input)
                }
                Cut::After(p) => {
                    input.meta.push(2);
                    position(p, &mut input)
                }
            }
        }
        u32::try_from(cuts.len()).map_err(|_| Refusal::WrongKey)? - 1
    };
    let words = spec(c);
    let mut h = vec![0; 2048 + words.len() * 4 + input.meta.len() * 4 + input.bytes.len() / 8];
    if !k::col_span_keys(&words, &input.meta, &input.bytes, mode, &mut h).unwrap() {
        return Err(
            if k::col_mark_request(pos.is_some(), false, 0).unwrap() == 4 {
                Refusal::WrongKey
            } else {
                Refusal::WrongSpan
            },
        );
    }
    let v = RecordView(&h);
    Ok(SpanKeys {
        prefix: v.bytes(h[5] as usize),
        lo: v.bytes(h[6] as usize),
        hi: if mode == 1 {
            v.bytes(h[7] as usize)
        } else {
            vec![]
        },
    })
}
pub(crate) fn cut_prefix(id: u32, prefix: &[u8]) -> Vec<u8> {
    let mut v = vec![0; 11 + prefix.len()];
    assert_ne!(k::col_cut_prefix(id, prefix, &mut v).unwrap(), 0);
    v
}
fn physical(prefix: &[u8], cut: &[u8], v: Option<u64>) -> Vec<u8> {
    let mut dst = vec![0; prefix.len() + cut.len() + 8];
    let n = k::col_mark_key(prefix, cut, v.unwrap_or_default(), v.is_some(), &mut dst).unwrap();
    assert_ne!(n, 0);
    dst.truncate(n as usize);
    dst
}
#[derive(Default)]
struct Index {
    words: Vec<u64>,
    data: Vec<u8>,
}
impl Index {
    fn key(&self, i: usize) -> &[u8] {
        &self.data[self.words[i] as usize..][..self.words[i + 1] as usize]
    }
    fn cover(&self, i: usize) -> Cover {
        Cover {
            generation: self.words[i + 2],
            loaded: self.words[i + 3] != 0,
        }
    }
    fn next(&self, lo: &[u8], hi: &[u8], last: usize, retiring: bool) -> usize {
        k::col_marks_next(
            &self.words,
            &self.data,
            lo,
            hi,
            u32::try_from(last).expect("collection ABI range"),
            retiring.into(),
        )
        .unwrap() as usize
    }
    fn put(&mut self, key: &[u8], c: Cover, mode: u32) {
        loop {
            match k::col_marks_put(
                &mut self.words,
                &mut self.data,
                key,
                c.generation,
                c.loaded,
                mode,
            )
            .unwrap()
            {
                0 => self.data.resize((self.data.len() * 2).max(128), 0),
                1 => self.words.resize((self.words.len() * 2).max(18), 0),
                2 => return,
                _ => unreachable!(),
            }
        }
    }
    fn stage(&mut self, w: &mut Writes, key: &[u8], c: Cover) -> Result<(), Refusal> {
        self.submit(w, key, c, 0)
    }
    fn submit(&mut self, w: &mut Writes, key: &[u8], c: Cover, mode: u32) -> Result<(), Refusal> {
        let result = match k::col_mark_write(mode, false, false).unwrap() {
            1 => w.mark(key.to_vec(), Some(c.encode())),
            2 => w.mark(key.to_vec(), None),
            3 => {
                w.forget_mark(key);
                Ok(())
            }
            _ => unreachable!(),
        };
        if k::col_mark_write(mode, true, result.is_err()).unwrap() == 4 {
            self.put(key, c, mode)
        }
        result
    }
}
#[derive(Default)]
pub(crate) struct Marks {
    ids: Vec<u64>,
    holes: Vec<Spans>,
    jobs: Jobs,
    points: Index,
}
fn query(
    store: &impl Store,
    jobs: &Jobs,
    staged: Option<&Marks>,
    id: u32,
    prefix: &[u8],
    cut: &[u8],
    before: bool,
    row: bool,
) -> Result<Cover, Refusal> {
    let mut start = [0; 1024];
    let mut end = [0; 1024];
    let n = k::col_cut_prefix(id, prefix, &mut start).unwrap() as usize;
    let lo = &start[..n];
    let m = k::col_mark_limit(lo, cut, before, &mut end).unwrap();
    let hi = &end[..m as usize];
    let limit = match k::col_mark_request(row, before, m).unwrap() {
        1 => Bound::Included(hi),
        2 => Bound::Excluded(hi),
        3 => return Err(Refusal::WrongSpan),
        4 => return Err(Refusal::WrongKey),
        _ => unreachable!(),
    };
    let mut found = None;
    store
        .range(
            Range {
                lo: Bound::Included(lo),
                hi: limit,
                limit: 1,
                reverse: true,
            },
            &mut |key, value| {
                found = Some((key.to_vec(), value.to_vec()));
                false
            },
        )
        .map_err(store_refusal)?;
    let (key, value) = found
        .as_ref()
        .map_or((&[][..], &[][..]), |(k, v)| (&k[..], &v[..]));
    let idx = staged.map(|s| &s.points);
    let mut out = [0; 3];
    if !k::col_mark_prior(
        idx.map_or(&[], |i| &i.words),
        idx.map_or(&[], |i| &i.data),
        lo,
        hi,
        before,
        found.is_some(),
        key,
        value,
        &mut out,
    )
    .unwrap()
    {
        return Err(Refusal::DamagedStore);
    }
    let (generation, loaded, _) = jobs.effective(
        staged.map(|s| &s.jobs),
        id,
        prefix,
        cut,
        before,
        out[0],
        out[1],
        out[2] != 0,
    );
    Ok(Cover { generation, loaded })
}
pub(crate) fn at_cut(
    store: &impl Store,
    jobs: &Jobs,
    c: &Collection<'_>,
    prefix: &[Value],
    cut: &Cut,
    before: bool,
) -> Result<Coverage, Refusal> {
    let s = projection(c, prefix, &[cut], None)?;
    at_encoded(store, jobs, c.id, &s.prefix, &s.lo, before).map(Cover::state)
}
pub(crate) fn at_encoded(
    store: &impl Store,
    jobs: &Jobs,
    id: u32,
    prefix: &[u8],
    cut: &[u8],
    before: bool,
) -> Result<Cover, Refusal> {
    query(store, jobs, None, id, prefix, cut, before, false)
}
pub(crate) fn at_row(
    store: &impl Store,
    jobs: &Jobs,
    c: &Collection<'_>,
    p: &Position,
) -> Result<u64, Refusal> {
    let s = projection(c, &[], &[], Some(p))?;
    Ok(query(store, jobs, None, c.id, &s.prefix, &s.lo, false, true)?.generation)
}
impl Marks {
    pub(crate) fn hides(&self, c: &Collection<'_>, p: &Position) -> bool {
        let slot = k::col_marks_id(&self.ids, c.id).unwrap() as usize;
        if slot == 0 {
            return false;
        }
        let s = projection(c, &[], &[], Some(p)).expect("validated position");
        self.holes[slot - 1].contains(&s.prefix, &s.lo)
    }
    pub(crate) fn into_jobs(self) -> Jobs {
        self.jobs
    }
    pub(crate) fn stage(
        &mut self,
        store: &impl Store,
        jobs: &Jobs,
        c: &Collection<'_>,
        s: SpanKeys,
        coverage: Coverage,
        mut runs: Option<&mut Vec<(Vec<u8>, u64)>>,
        w: &mut Writes,
    ) -> Result<(), Refusal> {
        let id = c.id;
        let prefix = cut_prefix(id, &s.prefix);
        let mut t = [0; 5];
        let mut low = Cover::INITIAL;
        let mut high = Cover::INITIAL;
        let mut table = Index::default();
        let mut effects = Index::default();
        let mut lo = vec![];
        let mut hi = vec![];
        loop {
            let step = k::col_marks_stage(
                &mut self.ids,
                id,
                coverage == Coverage::Hole,
                runs.is_some(),
                &mut t,
            )
            .unwrap();
            let version = t[2];
            match step {
                0 => return Ok(()),
                1 => {
                    self.holes.resize_with(t[1] as usize, Default::default);
                    t[2] = read_head(
                        store
                            .get(&family_key(id, 5, false))
                            .map_err(store_refusal)?,
                    )?
                }
                2 => low = query(store, jobs, Some(self), id, &s.prefix, &s.lo, false, false)?,
                3 => high = query(store, jobs, Some(self), id, &s.prefix, &s.hi, false, false)?,
                4 => self.points.stage(
                    w,
                    &physical(&prefix, &s.lo, Some(version)),
                    Cover {
                        generation: version,
                        loaded: false,
                    },
                )?,
                5 => self.holes[t[1] as usize - 1].add(&s),
                6 => {
                    let job = Job::new(s.clone(), low.generation);
                    let raw = job.encode()?;
                    w.mark(job.key(id, version), Some(raw.clone()))?;
                    self.jobs.put(id, version, &raw, false, false)?
                }
                7 => {
                    let mut bytes = vec![0; 8];
                    assert!(k::col_mark_key(&[], &[], version, true, &mut bytes)
                        .map(|n| n == 8)
                        .unwrap());
                    w.mark(family_key(id, 5, false), Some(bytes))?
                }
                8 => {
                    lo.resize(prefix.len() + s.lo.len(), 0);
                    hi.resize(prefix.len() + s.hi.len() + 8, 0);
                    if !k::col_mark_range(&prefix, &s.lo, &s.hi, &mut lo, &mut hi).unwrap() {
                        return Err(Refusal::WrongSpan);
                    }
                    let mut failure = None;
                    let r = store.range(
                        Range {
                            lo: Bound::Included(&lo),
                            hi: Bound::Included(&hi),
                            reverse: false,
                            limit: usize::MAX,
                        },
                        &mut |key, value| {
                            let budget = w.visit().err();
                            let mut generation = [0];
                            let status =
                                k::col_mark_scan(false, budget.is_some(), value, &mut generation)
                                    .unwrap();
                            let retired =
                                k::col_marks_retired(&self.points.words, &self.points.data, key)
                                    .unwrap();
                            match k::col_mark_overlay(status, retired).unwrap() {
                                0 => failure = Some(Refusal::DamagedStore),
                                4 => failure = budget,
                                3 => (),
                                v => table.put(
                                    key,
                                    Cover {
                                        generation: generation[0],
                                        loaded: v == 2,
                                    },
                                    1,
                                ),
                            }
                            failure.is_none()
                        },
                    );
                    if k::col_mark_scan(r.is_err(), failure.is_some(), &[], &mut [0]).unwrap() == 3
                    {
                        return Err(store_refusal(r.unwrap_err()));
                    }
                    if let Some(e) = failure {
                        return Err(e);
                    }
                }
                9 => {
                    let mut p = 0;
                    loop {
                        p = self.points.next(&lo, &hi, p, false);
                        if p == 0 {
                            break;
                        }
                        w.visit()?;
                        table.put(self.points.key(p), self.points.cover(p), 2)
                    }
                }
                10 => {
                    let mut p = 0;
                    loop {
                        p = table.next(&[], &[], p, false);
                        if p == 0 {
                            break;
                        }
                        let mut a = [0; 2];
                        if !k::col_mark_split(
                            &mut table.words,
                            &table.data,
                            &prefix,
                            u32::try_from(p).expect("collection ABI range"),
                            &mut a,
                        )
                        .unwrap()
                        {
                            return Err(Refusal::DamagedStore);
                        }
                        let cut = table.key(p)[prefix.len()..][..a[1] as usize].to_vec();
                        let cur = table.cover(p);
                        let (generation, _, covered) = jobs.effective(
                            Some(&self.jobs),
                            id,
                            &s.prefix,
                            &cut,
                            false,
                            a[0],
                            cur.generation,
                            cur.loaded,
                        );
                        if k::col_mark_edit(
                            &mut table.words,
                            u32::try_from(p).expect("collection ABI range"),
                            &s.lo,
                            &s.hi,
                            &cut,
                            a[0],
                            version,
                            covered,
                        )
                        .unwrap()
                        {
                            effects.put(
                                &physical(&prefix, &cut, Some(version)),
                                Cover {
                                    generation,
                                    loaded: true,
                                },
                                0,
                            )
                        }
                    }
                }
                11 => {
                    let target = runs.as_deref_mut().unwrap();
                    if k::col_mark_run(&mut t, low.generation).unwrap() {
                        target.push((s.lo.clone(), low.generation))
                    }
                    let mut p = 0;
                    loop {
                        p = effects.next(&[], &[], p, false);
                        if p == 0 {
                            break;
                        }
                        let (cut, _) = split_version(&effects.key(p)[prefix.len()..])?;
                        let g = effects.cover(p).generation;
                        if k::col_mark_run(&mut t, g).unwrap() {
                            target.push((cut.to_vec(), g))
                        }
                    }
                }
                12 => {
                    let mut p = 0;
                    loop {
                        p = table.next(&[], &[], p, true);
                        if p == 0 {
                            break;
                        }
                        let key = table.key(p);
                        let mode = k::col_mark_retire(
                            &self.points.words,
                            &self.points.data,
                            key,
                            table.words[p + 4] != 0,
                        )
                        .unwrap();
                        self.points.submit(w, key, Cover::INITIAL, mode)?
                    }
                }
                13 => {
                    let mut p = 0;
                    loop {
                        p = effects.next(&[], &[], p, false);
                        if p == 0 {
                            break;
                        }
                        self.points.stage(w, effects.key(p), effects.cover(p))?
                    }
                }
                14 => self.points.stage(
                    w,
                    &physical(&prefix, &s.lo, Some(version)),
                    Cover {
                        loaded: true,
                        ..low
                    },
                )?,
                15 => self
                    .points
                    .stage(w, &physical(&prefix, &s.hi, Some(version)), high)?,
                16 => return Err(Refusal::GenerationExhausted),
                17 => self.ids.resize((self.ids.len() * 2).max(9), 0),
                _ => unreachable!(),
            }
        }
    }
}
