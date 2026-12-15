use super::*;
use crate::k::*;
use exact_engine_api::FailureKind;

enum Payload {
    Started(Work<Exchange>),
    Aborted(Exchange),
    Pending(Exchange, Reply),
}
#[derive(Default)]
pub struct Faults {
    rows: Vec<u64>,
    blob: Vec<u8>,
    actions: Vec<Action>,
    queue: Vec<u64>,
    payloads: std::collections::BTreeMap<u64, Payload>,
    state: [u64; 2],
    kinds: Vec<u8>,
    #[cfg(test)]
    pub(crate) release_parked: bool,
    #[cfg(test)]
    pub(crate) wrong_answer: bool,
}
impl Faults {
    pub fn new(rows: Vec<Row>) -> Result<Self, String> {
        let mut f = Self::default();
        for row in rows {
            let at = f.blob.len();
            f.blob.extend_from_slice(row.prefix.as_bytes());
            let m = f.blob.len();
            let size = row.method.as_ref().map_or(u32::MAX as u64, |v| {
                f.blob.extend_from_slice(v.as_bytes());
                v.len() as u64
            });
            f.kinds.push(match &row.action {
                Action::Pass => 0,
                Action::Answer(_) => 1,
                Action::Unreachable => 2,
                Action::Dropped { .. } => 3,
            });
            f.actions.push(row.action);
            f.rows.extend([
                at as u64,
                row.prefix.len() as u64,
                m as u64,
                size,
                row.times.map_or(u64::MAX, u64::from),
                row.after,
                row.park as u64,
                f.actions.len() as u64 + 2,
                0,
                0,
            ]);
        }
        match loader_faults(&mut f.rows, &f.blob).unwrap() {
            1 => return Err("fault prefix is empty: supply a URL prefix".into()),
            2 => return Err("fault times is zero: supply a positive count".into()),
            3 => return Err("invalid fault table".into()),
            n => f.rows.truncate(n as usize - 4),
        }
        Ok(f)
    }
    pub fn clock(&mut self, now: Time) {
        loader_fault_clock(&mut self.state, now).unwrap();
    }
    pub fn pass(&mut self, prefix: &str) -> bool {
        loader_pass(&mut self.rows, &self.blob, prefix.as_bytes()).unwrap()
    }
    pub fn hits(&self) -> Vec<u32> {
        self.rows.chunks_exact(10).map(|a| a[8] as u32).collect()
    }
    fn enqueue(&mut self, kind: u64, key: u64, payload: Payload, pending: [u64; 3]) {
        let id = loader_fault_slot(&mut self.state).unwrap();
        if !loader_enqueue(&mut self.queue, kind, key, id, &pending).unwrap() {
            self.queue.resize(1 + (self.payloads.len() + 1) * 6, 0);
            assert!(loader_enqueue(&mut self.queue, kind, key, id, &pending).unwrap());
        }
        self.payloads.insert(id, payload);
    }
    fn drain(
        &mut self,
        op: u32,
        key: u64,
        mut emit: impl FnMut(Payload),
        mut park: impl FnMut(usize, Exchange),
    ) -> Result<(), String> {
        if self.queue.is_empty() {
            return Ok(());
        }
        let mut cursor = 0;
        loop {
            let i = loader_queue(&self.queue, cursor, op, key).unwrap();
            if i as u64 == self.queue[0] {
                break;
            }
            let p = 1 + 6 * i as usize;
            let (id, row) = (self.queue[p + 2], self.queue[p + 3] as usize);
            let x = match &self.payloads[&id] {
                Payload::Pending(x, _) | Payload::Aborted(x) => x,
                Payload::Started(w) => &w.capability,
            };
            #[cfg(test)]
            let unpark = self.release_parked;
            #[cfg(not(test))]
            let unpark = false;
            let action = loader_transfer(
                &mut self.queue,
                i,
                op,
                self.state[0],
                x.live(),
                x.failure().is_some(),
                unpark,
            )
            .unwrap();
            cursor = i;
            match action {
                0 => cursor += 1,
                2 => {
                    park(row, x.clone());
                    cursor += 1;
                }
                5 => break,
                6 => return Err("exchange ended: issue a new request".into()),
                _ => {
                    let value = self.payloads.remove(&id).unwrap();
                    match action {
                        1 => drop(value),
                        4 => {
                            if let Payload::Pending(x, _) = value {
                                let r = x.failure().unwrap();
                                emit(Payload::Pending(x, r))
                            }
                        }
                        _ => {
                            #[cfg(test)]
                            let value = match value {
                                Payload::Pending(x, _) if op == 3 && self.wrong_answer => {
                                    Payload::Pending(
                                        x,
                                        Reply::Failed {
                                            kind: FailureKind::Network,
                                            message: "seeded wrong answer".into(),
                                        },
                                    )
                                }
                                v => v,
                            };
                            emit(value);
                        }
                    }
                    if op == 4 {
                        break;
                    }
                }
            }
        }
        Ok(())
    }
    pub fn take_started(&mut self) -> Vec<Work<Exchange>> {
        let mut v = vec![];
        self.drain(
            1,
            0,
            |p| {
                if let Payload::Started(w) = p {
                    v.push(w)
                }
            },
            |_, _| {},
        )
        .unwrap();
        v
    }
    pub fn take_aborted(&mut self) -> Vec<Exchange> {
        let mut v = vec![];
        self.drain(
            2,
            0,
            |p| {
                if let Payload::Aborted(x) = p {
                    v.push(x)
                }
            },
            |_, _| {},
        )
        .unwrap();
        v
    }
    pub fn settle(&mut self, now: Time) -> Settled {
        self.clock(now);
        let mut s = Settled::default();
        self.drain(
            3,
            0,
            |p| {
                if let Payload::Pending(x, r) = p {
                    s.completed.push((x, r))
                }
            },
            |i, x| s.parked.push((i, x)),
        )
        .unwrap();
        s
    }
    pub fn release(&mut self, exchange: &Exchange) -> Result<(Exchange, Reply), String> {
        let mut result = None;
        self.drain(
            4,
            exchange.identity(),
            |p| {
                if let Payload::Pending(x, r) = p {
                    result = Some((x, r))
                }
            },
            |_, _| {},
        )?;
        result.ok_or_else(|| "exchange is not parked: select a token reported by settle".into())
    }
    pub(crate) fn forget(&mut self, exchange: &Exchange) {
        self.drain(5, exchange.identity(), drop, |_, _| {}).unwrap();
    }
}
impl Transport for Faults {
    fn start(&mut self, exchange: Exchange, request: &Request) {
        let key = exchange.identity();
        self.enqueue(
            1,
            key,
            Payload::Started(Work {
                capability: exchange.clone(),
                target: request.target.clone(),
                method: request.method.clone(),
                url: request.url.clone(),
                headers: request.headers.clone(),
                body: request.body.clone(),
                forced: request.forced,
                cacheable: request.cacheable,
            }),
            [0; 3],
        );
        let mut pending = [0; 3];
        let k = loader_fault_start(
            &mut self.rows,
            &self.blob,
            request.url.as_bytes(),
            request.method.as_bytes(),
            self.state[0],
            &mut pending,
        )
        .unwrap();
        let reply = match loader_fault_action(k, &self.kinds).unwrap() {
            0 => return,
            1 => {
                let Action::Answer(r) = &self.actions[k as usize - 3] else {
                    unreachable!()
                };
                r.clone()
            }
            2 => Reply::Failed {
                kind: FailureKind::Network,
                message: format!("unreachable server: {}; retry when reachable", request.url),
            },
            3 => {
                let Action::Dropped { status, headers } = &self.actions[k as usize - 3] else {
                    unreachable!()
                };
                Reply::Failed{kind:FailureKind::Network,message:format!("connection dropped after headers: status {status}, headers {headers:?}; retry the exchange")}
            }
            _ => unreachable!(),
        };
        self.enqueue(3, key, Payload::Pending(exchange, reply), pending);
    }
    fn abort(&mut self, x: &Exchange) {
        self.drain(6, x.identity(), drop, |_, _| {}).unwrap();
        self.enqueue(2, x.identity(), Payload::Aborted(x.clone()), [0; 3]);
    }
}
