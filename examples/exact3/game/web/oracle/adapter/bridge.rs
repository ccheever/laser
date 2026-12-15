//! Optional publication and event exports; each page links the readers it uses.
use crate::{core::data, k, Entry, Reader, Session};
use exact_game_core::{Outbound, Publish};
use exact_game_session::PublicationReader;
#[cfg(all(test, debug_assertions))]
use std::collections::HashMap;
use std::collections::VecDeque;

/// Encoded host value (0), event (1), loss (2), withdrawal (3), refusal (4) or snapshot end (5).
#[derive(Clone, Debug, PartialEq, Eq, exact_game_core::Data)]
pub struct HostRecord {
    pub kind: u8,
    #[data(owned)]
    pub name: String,
    #[data(owned)]
    pub payload: Vec<u8>,
}
impl HostRecord {
    fn new(kind: u8, name: &str, payload: &[u8]) -> Self {
        Self {
            kind,
            name: name.into(),
            payload: payload.into(),
        }
    }
    fn refused(name: &str, field: &str, actual: u32, limit: u32, unit: u8) -> Self {
        let mut payload = vec![0; 9 + field.len()];
        k::gw_refusal(&mut payload, unit, actual, limit, field.as_bytes()).unwrap();
        Self::new(4, name, &payload)
    }
}
type Held = (Vec<u8>, usize, Vec<String>, bool);
fn write(s: &mut Session, queue: &mut VecDeque<HostRecord>, held: &mut Held) -> u32 {
    let mut count = 0;
    let mut used = 4;
    s.output.clear();
    let room = k::gw_room(0, 0, queue.len() as u32).unwrap() as usize;
    if room == 0 {
        return 0;
    }
    s.output.resize(room, 0);
    while let Some(mut row) = queue.pop_front() {
        let n = held.0.len() as u32;
        let name = row.name.as_bytes();
        let size = row.payload.len() as u32;
        let previous = k::gw_held(&mut held.0, n, name, 1, 0).unwrap();
        let plan = k::gw_packet(
            row.kind,
            name.len() as u32,
            size,
            previous,
            held.1 as u32,
            used,
        )
        .unwrap();
        let flags = plan as u32;
        if flags & 1 != 0 {
            held.2.push(row.name.clone());
        }
        if flags & 3 != 0 {
            row.kind = k::gw_commit(row.kind, flags).unwrap();
            row.payload.resize(k::gw_room(2, 0, 0).unwrap() as usize, 0);
            k::gw_reject(
                &mut row.payload,
                flags,
                name.len() as u32,
                size,
                previous,
                held.1 as u32,
            )
            .unwrap();
        }
        if flags & 256 != 0 {
            queue.push_front(row);
            break;
        }
        held.3 |= flags & 512 != 0;
        held.1 = (plan >> 32) as usize;
        if matches!(row.kind, 0 | 3) {
            held.0
                .resize(k::gw_room(1, n, name.len() as u32).unwrap() as usize, 0);
            let end = k::gw_held(&mut held.0, n, name, row.kind.into(), size).unwrap();
            assert_ne!(end, u32::MAX);
            held.0.truncate(end as usize);
        }
        used = k::gw_row(&mut s.output, used, count, row.kind, name, &row.payload).unwrap();
        assert_ne!(used, u32::MAX);
        count += 1;
    }
    s.output
        .truncate(k::gw_room(3, used, count).unwrap() as usize);
    0
}
type TakeMessages = fn(&mut Session, &Reader, &mut Vec<HostRecord>) -> u32;
fn live<T>(result: Result<T, exact_game_session::Refusal>) -> T {
    result.unwrap_or_else(|_| panic!("a live publication reader"))
}
/// One page's publication cursor and its separately attached event reader.
#[derive(Default)]
pub struct Bridge {
    publications: Option<PublicationReader>,
    messages: Option<(Reader, TakeMessages)>,
    pending: VecDeque<HostRecord>,
    held: Held,
    omitted: Vec<u8>,
    epoch: u64,
}
impl Bridge {
    fn offer(&mut self, rows: &mut Vec<HostRecord>, name: &str, value: Option<&Publish>) {
        self.held
            .2
            .retain(|waiting| k::gw_retain(waiting.as_bytes(), name.as_bytes()).unwrap());
        let n = self.omitted.len() as u32;
        let omitted = k::gw_held(&mut self.omitted, n, name.as_bytes(), 1, 0).unwrap() != 0;
        let kind = k::gw_offer(
            omitted,
            value.is_some(),
            value.and_then(Publish::refusal).is_some(),
        )
        .unwrap();
        if kind != 255 {
            rows.push(if let Some(r) = value.and_then(Publish::refusal) {
                HostRecord::refused(name, &r.0, r.1, r.2, r.3)
            } else {
                let bytes = value.map_or(&[][..], Publish::bytes);
                HostRecord::new(kind, name, bytes)
            });
        }
    }
    /// Omits a manifest name without a plain form before any publication is taken.
    pub fn omit(&mut self, s: &mut Session) -> u32 {
        let done = data::decode::<String>(&s.bytes).map(|name| {
            let at = self.omitted.len();
            self.omitted.resize(
                k::gw_room(1, at as u32, name.len() as u32).unwrap() as usize,
                0,
            );
            let n = k::gw_held(&mut self.omitted, at as u32, name.as_bytes(), 0, 1).unwrap();
            assert_ne!(n, u32::MAX);
            self.omitted.truncate(n as usize)
        });
        s.done(done.map_err(|error| crate::refusal::bad_input(crate::refusal::decode_error(error))))
    }

    /// Attaches publications only when the page supplied that callback.
    pub fn new(s: &mut Session, publications: bool) -> Self {
        Self {
            publications: publications.then(|| s.shared().publications()),
            ..Self::default()
        }
    }
    /// The current publication history, even while an older packet waits for credit.
    pub fn history(&mut self, s: &mut Session) -> u64 {
        self.publications
            .as_mut()
            .map_or(0, |reader| live(s.shared().publication_history(reader)))
    }
    /// Encodes changed publications, withdrawals and attached events; an unchanged take is empty.
    pub fn take(&mut self, s: &mut Session) -> u32 {
        let epoch = self.history(s);
        let flags = k::gw_take(
            self.epoch,
            epoch,
            !self.pending.is_empty(),
            self.publications.is_some(),
            self.held.3,
            self.messages.is_some(),
        )
        .unwrap();
        self.epoch = epoch;
        let mut rows = Vec::new();
        let mut step = 0;
        let mut failure = None;
        let mut code = 0;
        loop {
            step = k::gw_batch(flags, step, failure.is_some() || code != 0).unwrap();
            match step {
                1 => {
                    self.pending.clear();
                    self.held = Default::default();
                }
                2 => return write(s, &mut self.pending, &mut self.held),
                4 => {
                    let mut reader = self.publications.take().unwrap();
                    failure = s
                        .shared()
                        .take_publications(&mut reader, &mut |p| {
                            self.offer(&mut rows, p.name(), p.value())
                        })
                        .err();
                    self.publications = Some(reader);
                }
                8 => {
                    self.held.3 = false;
                    live(s.shared().read(|sim| {
                        for name in std::mem::take(&mut self.held.2) {
                            if let Some(value) = sim.looks().publication(&name) {
                                self.offer(&mut rows, &name, Some(value));
                            }
                        }
                    }));
                }
                16 => {
                    let (reader, take) = self.messages.as_ref().unwrap();
                    code = take(s, reader, &mut rows);
                }
                32 => rows.push(HostRecord::new(5, "", &[])),
                64 => {
                    self.pending.extend(rows);
                    return write(s, &mut self.pending, &mut self.held);
                }
                128 => return failure.map_or(code, |e| s.done(Err(e))),
                _ => unreachable!(),
            }
        }
    }
}
/// Attaches confirmed events. A publication-only export never links this function.
pub fn bridge_messages(s: &mut Session, bridge: &mut Bridge) -> u32 {
    bridge.messages = Some((s.reader(), take_messages));
    0
}
fn take_messages(s: &mut Session, reader: &Reader, rows: &mut Vec<HostRecord>) -> u32 {
    s.take(reader, &mut |_, unread| {
        let header = k::gw_message(true, unread.lost, false).unwrap();
        if header != 0 {
            let mut bytes = [0; 8];
            k::gw_word(&mut bytes, 0, 8, unread.lost).unwrap();
            rows.push(HostRecord::new(header, "", &bytes));
        }
        for entry in unread.entries {
            let msg = match entry {
                Entry::Out {
                    out: Outbound::Message(m),
                    ..
                } => Some(m),
                _ => None,
            };
            let kind = k::gw_message(false, 0, msg.is_some()).unwrap();
            if kind != 0 {
                let m = msg.unwrap();
                rows.push(HostRecord::new(kind, &m.topic, &m.payload));
            }
        }
    })
}
/// Exports publications and control reconciliation, without event delivery.
#[macro_export]
macro_rules! export_bridge {
    () => {
        $crate::calls! {
            bridge_new(s, publications: bool) -> *mut $crate::Bridge = Box::into_raw(Box::new($crate::Bridge::new(s, publications)));
            bridge_omit(s, reader: &mut $crate::Bridge) -> u32 = reader.omit(s);
            bridge_holding(s) -> u32 = $crate::bridge_holding(s);
            bridge_history(s, reader: &mut $crate::Bridge) -> u64 = reader.history(s);
            bridge_take(s, reader: &mut $crate::Bridge) -> u32 = reader.take(s);
        }
    };
}
/// Exports confirmed messages separately from publications.
#[macro_export]
macro_rules! export_messages {
    () => {
        $crate::calls! {
            messages_attach(s, reader: &mut $crate::Bridge) -> u32 = $crate::bridge_messages(s, reader);
        }
    };
}
/// Returns the world's held and pending inputs for reconciliation after a reset.
pub fn bridge_holding(s: &mut Session) -> u32 {
    let done = s.shared().read(|sim| sim.holding());
    let done = done.map(|held| s.output = data::encode(&held));
    s.done(done)
}
