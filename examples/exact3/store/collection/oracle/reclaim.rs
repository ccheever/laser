mod decisions {
    use super::{split_version, vector, Cover, Refusal};
    struct Change {
        key: Vec<u8>,
        generation: u64,
    }
    enum Search {
        Found(Change),
        After(Vec<u8>),
    }
    fn find(key: Vec<u8>, value: Vec<u8>, generation: u64) -> Result<Search, Refusal> {
        Ok({ /*find*/ })
    }
    struct Plan {
        complete: bool,
        overflow: Option<(usize, u8)>,
        deletes: Vec<u8>,
    }
    struct Job {
        pressured: bool,
        cursor: u8,
    }
    fn deletions(keys: &[u8], _: Option<()>) -> Result<u8, Refusal> {
        Ok(4 + keys.len() as u8)
    }
    fn durability(strict: bool) -> bool {
        strict
    }
    struct Replay {
        reclaim_steps: u8,
        replies: u16,
        trace: Vec<u8>,
    }
    impl Replay {
        fn call(&mut self, tag: u8) -> Result<(), Refusal> {
            self.trace.push(tag);
            let code = self.replies % 4;
            self.replies /= 4;
            match code {
                0 => Ok(()),
                1 => Err(Refusal::Busy),
                2 => Err(Refusal::Full),
                _ => Err(Refusal::LostAuthority),
            }
        }
        fn commit(&mut self, batch: &u8, strict: bool) -> Result<(), Refusal> {
            self.call(*batch + strict as u8)
        }
        fn drain_store(&mut self) -> Result<(), Refusal> {
            self.call(3)
        }
        fn accept_reclaim(&mut self, _: (), _: (), next: Job, complete: bool, strict: bool) {
            self.trace.extend([
                10,
                complete as u8,
                strict as u8,
                next.pressured as u8,
                next.cursor,
            ]);
        }
        fn decide(&mut self, plan: Plan, mut next: Job) -> Result<(), Refusal> {
            let (batch, id, generation) = (1, (), ());
            /*commit*/
            Ok(())
        }
    }
    pub fn cases() {
        for i in 0..320u16 {
            let replies = i.wrapping_mul(173) % 1024;
            let mut r = Replay {
                reclaim_steps: if i & 1 == 0 { 9 } else { 3 },
                replies,
                trace: vec![],
            };
            let p = Plan {
                complete: i & 2 != 0,
                overflow: match i % 3 {
                    0 => None,
                    1 => Some((0, 0)),
                    _ => Some((2, 2)),
                },
                deletes: vec![0; 4],
            };
            let next = Job {
                pressured: i & 4 != 0,
                cursor: 4,
            };
            let meta = [
                r.reclaim_steps,
                p.complete as u8,
                p.overflow.map_or(4, |x| x.1),
                next.pressured as u8,
            ];
            if r.decide(p, next).is_err() {
                r.trace.push(11)
            }
            vector("reclaim", &[&meta, &replies.to_be_bytes(), &r.trace]);
        }
        for n in [0u64, 1, 4, 6, u64::MAX] {
            for generation in [4u64, 6, u64::MAX] {
                for size in [0, 8, 9] {
                    for saved in [0u64, 5, u64::MAX] {
                        let mut k = vec![1];
                        k.extend(n.to_be_bytes());
                        k.truncate(size);
                        let mut v = vec![1];
                        v.extend(saved.to_be_bytes());
                        let (code, g) = match find(k.clone(), v.clone(), generation) {
                            Err(_) => (0, 0),
                            Ok(Search::After(_)) => (1, 0),
                            Ok(Search::Found(c)) => (2, c.generation),
                        };
                        vector(
                            "cut",
                            &[
                                &[size as u8, code],
                                &generation.to_be_bytes(),
                                &g.to_be_bytes(),
                                &v,
                                &k,
                            ],
                        );
                    }
                }
            }
        }
    }
}
pub fn decisions() {
    decisions::cases()
}
