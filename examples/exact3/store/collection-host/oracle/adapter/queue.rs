mod k {
    include!(env!("K_QUEUE"));
}
pub use stock::queue::{Applied, Kind, Over, Price, Request, Step, Store, LIGHT};

pub fn price(entries: impl IntoIterator<Item = (usize, usize)>) -> Result<Price, Over> {
    let pairs: Vec<_> = entries
        .into_iter()
        .flat_map(|(k, v)| [k as u64, v as u64])
        .collect();
    let mut dst = [0; 2];
    let status = if cfg!(ch_checked) {
        k::ch_price_mode(&pairs, true, &mut dst)
    } else {
        k::ch_price(&pairs, &mut dst)
    }
    .unwrap();
    match status {
        0 => Ok(Price {
            packet: dst[0] as usize,
            record: dst[1] as usize,
        }),
        1 => Err(Over {
            actual: dst[0] as usize,
            limit: dst[1] as usize,
        }),
        3 => panic!("attempt to add with overflow"),
        _ => unreachable!(),
    }
}

pub struct Queue<R> {
    k: k::host::Session,
    held: Option<R>,
}
impl<R> Default for Queue<R> {
    fn default() -> Self {
        let mut k = k::host::Session::new(1).unwrap();
        k.create(0).unwrap();
        Self { k, held: None }
    }
}
impl<R> Queue<R> {
    pub fn push(&mut self, r: Request) {
        assert!(self.k.push(0, r.kind as u32, r.ticket, &r.bytes).unwrap());
    }
    pub fn settle(&mut self) {
        assert!(self.k.control(0, 0).unwrap());
    }
    pub fn step(&mut self, store: &mut impl Store<Reply = R>) -> Step<R> {
        let mut reply = None;
        let mut command = self.k.drive(0, 0, 0).unwrap();
        loop {
            let mut packet = 0;
            let value = match command {
                0 => return Step::Idle,
                1 | 12 => return Step::Progress,
                2 => return Step::MaintenanceRefused,
                3 => return Step::Reply(self.k.ticket(0).unwrap(), reply.unwrap()),
                11 => {
                    self.held = reply;
                    return Step::Progress;
                }
                13 => return Step::Reply(self.k.ticket(0).unwrap(), self.held.take().unwrap()),
                4..=7 => {
                    let mut b = vec![0; self.k.packet(0).unwrap() as usize];
                    assert!(self.k.copy(0, &mut b).unwrap());
                    match command {
                        4 => {
                            reply = Some(store.read(&b));
                            0
                        }
                        5 => {
                            let r = store.barrier(&b);
                            let tag = r.is_err() as u32;
                            reply = Some(r.unwrap_or_else(|x| x));
                            tag
                        }
                        _ => match store.apply(&b, command == 7) {
                            Applied::Deferred => 2,
                            Applied::Busy(r) => {
                                reply = Some(r);
                                1
                            }
                            Applied::Answer {
                                reply: r,
                                packet: p,
                            } => {
                                reply = Some(r);
                                if let Some(n) = p {
                                    packet = n as u64;
                                    3
                                } else {
                                    0
                                }
                            }
                        },
                    }
                }
                8 => store.debt(self.k.packet(0).unwrap() as usize),
                9 => store.maintain().map_or(0, |x| 1 + x as u32),
                10 => store.reclaim().map_or(0, |x| 1 + x as u32),
                _ => unreachable!("invalid store completion"),
            };
            command = self.k.drive(0, value, packet).unwrap();
        }
    }
}
