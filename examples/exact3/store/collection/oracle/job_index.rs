use exact_store_api::{Refusal as Failure, Value as Bytes};
use std::cell::RefCell;
struct JobStore {
    variant: u8,
    log: RefCell<Vec<u8>>,
}
impl StoreRead for JobStore {
    fn read(&self, _: &[u8]) -> Result<Option<Bytes>, Failure> {
        panic!()
    }
    fn read_many(&self, _: &[&[u8]]) -> Result<Vec<Option<Bytes>>, Failure> {
        panic!()
    }
    fn visit(
        &self,
        range: Range<'_>,
        callback: &mut dyn FnMut(&[u8], &[u8]) -> bool,
    ) -> Result<(), Failure> {
        let (Bound::Included(lo), Bound::Excluded(hi)) = (range.lo, range.hi) else {
            panic!()
        };
        assert_eq!((range.limit, range.reverse), (usize::MAX, false));
        let mut trace = self.log.borrow_mut();
        trace.push(1);
        trace.extend(lo);
        trace.extend(hi);
        let id = lo[5] as u32;
        for generation in if id == 7 {
            vec![2, 3, 7]
        } else if id == 8 {
            vec![2, 4]
        } else {
            vec![]
        } {
            let job = Job::new(
                SpanKeys {
                    prefix: vec![7],
                    lo: vec![generation as u8],
                    hi: vec![10],
                },
                0,
            );
            let mut key = job.key(id, generation);
            let mut value = job.encode().unwrap();
            if id == 8 && generation == 4 {
                if self.variant == 1 {
                    key.pop();
                }
                if self.variant == 2 || self.variant == 3 {
                    value.pop();
                }
            }
            trace.extend([key.len() as u8, value.len() as u8]);
            trace.extend(&key);
            trace.extend(&value);
            let more = callback(&key, &value);
            trace.push(more as u8);
            if !more {
                break;
            }
        }
        trace.push(0);
        if id == 8 && self.variant >= 3 {
            trace.push(5);
            Err(Failure::Busy)
        } else {
            trace.push(0);
            Ok(())
        }
    }
}
pub fn index_cases() {
    for variant in 0..5 {
        let store = JobStore {
            variant,
            log: RefCell::default(),
        };
        let result = load(&crate::fixture::SCHEMA, &store);
        let mut trace = store.log.into_inner();
        trace.push(0);
        match result {
            Ok(open) => {
                trace.extend([0, 0]);
                for (&id, jobs) in open.iter() {
                    for (&generation, job) in jobs.iter() {
                        let bytes = job.encode().unwrap();
                        trace.extend([id as u8, generation as u8, bytes.len() as u8]);
                        trace.extend(bytes);
                    }
                }
            }
            Err((id, why)) => trace.extend([
                match why {
                    Refusal::Busy => 15,
                    Refusal::DamagedStore => 17,
                    _ => panic!(),
                },
                id as u8,
            ]),
        }
        super::vector("job_load", &[&trace]);
    }
    for before in [false, true] {
        for forward in [false, true] {
            let mut open = Jobs::new();
            let mut trace = vec![before as u8, forward as u8];
            for (id, generation, lower, remove) in [
                (8, 3, 1, false),
                (7, 3, 3, false),
                (7, 2, 1, false),
                (7, 5, 4, false),
                (7, 3, 5, false),
                (7, 2, 1, true),
                (8, 3, 1, true),
                (7, 5, 4, true),
                (7, 3, 5, true),
            ] {
                let mut job = Job::new(
                    SpanKeys {
                        prefix: vec![7],
                        lo: vec![lower],
                        hi: vec![lower + 2],
                    },
                    1,
                );
                job.pressured = lower == 5 || lower == 4;
                let raw = job.encode().unwrap();
                trace.extend([
                    id as u8,
                    generation as u8,
                    remove as u8,
                    job.pressured as u8,
                    raw.len() as u8,
                ]);
                trace.extend(raw);
                if remove {
                    open.get_mut(&id).unwrap().remove(&generation);
                } else {
                    open.get_or_insert(id, Map::new).insert(generation, job);
                }
                let best = open
                    .iter()
                    .filter_map(|(&id, jobs)| jobs.first_key_value().map(|(&n, j)| (n, id, j)))
                    .min_by_key(|&(n, id, _)| (n, id));
                if let Some((n, id, j)) = best {
                    trace.extend([n as u8, id as u8, j.pressured as u8])
                } else {
                    trace.extend([0; 3])
                }
                let mut near = if forward { 12u8 } else { 0 };
                let at = if forward { 2u8 } else { 8 };
                let mut cover = 0;
                if let Some(jobs) = open.get(&7) {
                    for (&n, j) in jobs.iter() {
                        if j.span.covers(&[7], &[5], before) {
                            cover = n
                        }
                        for cut in [&j.span.lo, &j.span.hi] {
                            let k = cut[0];
                            if if forward {
                                at < k && k < near
                            } else {
                                near < k && k < at
                            } {
                                near = k
                            }
                        }
                    }
                }
                trace.extend([cover as u8, near]);
            }
            super::vector("job_map", &[&trace]);
        }
    }
}
