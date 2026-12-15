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
    actions: Vec<u64>,
    answers: Vec<Reply>,
    queue: Vec<u64>,
    payloads: std::collections::BTreeMap<u64, Payload>,
    state: [u64; 2],
    #[cfg(test)]
    pub(crate) release_parked: bool,
    #[cfg(test)]
    pub(crate) wrong_answer: bool,
}
fn message(tag: u32, status: u64, text: &[u8]) -> String {
    let mut dst = vec![0; text.len() + 96];
    let len = loader_fault_message(tag, status, text, &mut dst).unwrap();
    dst.truncate(len as usize);
    String::from_utf8(dst).unwrap()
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
            let action = match row.action {
                Action::Pass => [0; 4],
                Action::Answer(reply) => {
                    let i = f.answers.len();
                    f.answers.push(reply);
                    [1, i as u64, 0, 0]
                }
                Action::Unreachable => [2, 0, 0, 0],
                Action::Dropped { status, headers } => {
                    let start = f.blob.len();
                    let (text, fields) = crate::cache::flatten(&headers);
                    let mut out = vec![0; text.len() + 12 * headers.len() + 2];
                    loop {
                        let n = loader_debug_headers(&text, &fields, &mut out).unwrap();
                        if n != u32::MAX {
                            f.blob.extend_from_slice(&out[..n as usize]);
                            break;
                        }
                        let size = out.len().saturating_mul(2).min(u32::MAX as usize);
                        if size == out.len() {
                            return Err(message(3, 0, &[]));
                        }
                        out.resize(size, 0);
                    }
                    [3, status.into(), start as u64, f.blob.len() as u64]
                }
            };
            f.actions.extend(action);
            f.rows.extend([
                at as u64,
                row.prefix.len() as u64,
                m as u64,
                size,
                row.times.map_or(u64::MAX, u64::from),
                row.after,
                row.park as u64,
                (f.actions.len() / 4) as u64 + 2,
                0,
                0,
            ]);
        }
        match loader_faults(&mut f.rows, &f.blob).unwrap() {
            tag @ 1..=3 => return Err(message(tag, 0, &[])),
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
        self.rows
            .chunks_exact(10)
            .map(|a| u32::try_from(a[8]).expect("K index out of range"))
            .collect()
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
                6 => return Err(message(6, 0, &[])),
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
        result.ok_or_else(|| message(5, 0, &[]))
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
        let mut out = [0; 3];
        let reply = match loader_fault_action(k, &self.actions, &mut out).unwrap() {
            0 => return,
            1 => self.answers[out[0] as usize].clone(),
            2 => Reply::Failed {
                kind: FailureKind::Network,
                message: message(7, 0, request.url.as_bytes()),
            },
            3 => Reply::Failed {
                kind: FailureKind::Network,
                message: message(8, out[0], &self.blob[out[1] as usize..out[2] as usize]),
            },
            _ => unreachable!(),
        };
        self.enqueue(3, key, Payload::Pending(exchange, reply), pending);
    }
    fn abort(&mut self, x: &Exchange) {
        self.drain(6, x.identity(), drop, |_, _| {}).unwrap();
        self.enqueue(2, x.identity(), Payload::Aborted(x.clone()), [0; 3]);
    }
}
