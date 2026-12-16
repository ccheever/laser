pub(super) mod bindings {
    include!(env!("AIM_STORE"));
}
use super::Pending;
use bindings::host::Session;
use std::cell::RefCell;

pub(super) fn owner() -> RefCell<Session> {
    let mut store = Session::new(1).unwrap();
    store.create(0).unwrap();
    RefCell::new(store)
}

use super::Target;
use exact_engine_api::{
    reply_authority::ReplyStamp, Construction, Event, Observation, ScrollMotion, ScrollPosition,
    ShownIdentity,
};

// K stores the event and its recursively shown wrappers. Only the private
// authority stamp lacks a lossless public conversion to a scalar.
// These opaque handles are indexed by K's slot, never by queue order.
// Normal events need no additional allocation.
#[derive(Default)]
struct Handles {
    stamp: Option<ReplyStamp>,
    parts: Vec<RefCell<Session>>,
}

pub(super) struct Queue {
    store: RefCell<Session>,
    handles: Vec<Handles>,
    issued: Option<ReplyStamp>,
    #[cfg(test)]
    edited: Option<(usize, Pending)>,
}

impl Queue {
    pub fn new() -> Self {
        Self {
            store: owner(),
            handles: Vec::new(),
            issued: None,
            #[cfg(test)]
            edited: None,
        }
    }
    // The engine transfers its Vec at the boundary. Consume it completely
    // before running the captured callback. An empty transfer needs no owner.
    pub fn park(events: impl Iterator<Item = Event>) -> Option<Self> {
        let mut queue = None;
        for e in events {
            queue
                .get_or_insert_with(Self::new)
                .push_back(Pending::Engine(e));
        }
        queue
    }

    pub fn restore(parked: Option<Self>, posted: Vec<Event>) -> Vec<Event> {
        let Some(mut queue) = parked else {
            return posted;
        };
        queue.extend(posted.into_iter().map(Pending::Engine));
        queue
            .iter()
            .map(|p| match p {
                Pending::Engine(event) => event,
                Pending::Shown(..) => unreachable!("only engine events are parked"),
            })
            .collect()
    }

    pub fn remember(&mut self, shown: ShownIdentity) {
        let c = shown.construction;
        assert!(self
            .store
            .get_mut()
            .remember(0, c.session, c.generation)
            .unwrap());
        self.issued = Some(c.stamp);
    }
    pub fn shown(&self) -> Option<ShownIdentity> {
        let mut dst = [0; 2];
        self.store
            .borrow_mut()
            .identity(0, &mut dst)
            .unwrap()
            .then(|| ShownIdentity {
                construction: Construction {
                    session: dst[0],
                    generation: dst[1],
                    stamp: self.issued.unwrap(),
                },
            })
    }
    pub fn len(&self) -> usize {
        self.store.borrow_mut().pending(0).unwrap() as usize
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn slot(&self, i: usize) -> usize {
        self.store
            .borrow_mut()
            .index(0, i.try_into().unwrap())
            .unwrap() as usize
    }

    pub fn push_back(&mut self, value: Pending) {
        let mut w = [0u64; 23];
        #[cfg(exact_native)]
        let secure = matches!(&value, Pending::Shown(_, _, _, true));
        let (mut event, stamp) = match value {
            Pending::Engine(e) => (e, None),
            Pending::Shown(shown, t, e, ..) => {
                let c = shown.construction;
                w[..6].copy_from_slice(&[
                    1,
                    c.session,
                    c.generation,
                    t.revision,
                    t.node.into(),
                    t.generation.into(),
                ]);
                #[cfg(exact_native)]
                {
                    w[6] = secure as u64;
                }
                (e, Some(c.stamp))
            }
        };
        let mut chain = Vec::new();
        while let Event::Shown {
            revision,
            generation,
            input,
        } = event
        {
            chain.extend([revision, u64::from(generation)]);
            event = *input;
        }
        let mut data = Vec::new();
        match event {
            Event::Press { node } => {
                w[7] = 1;
                w[9] = node.into();
            }
            Event::Text { node, text } => {
                w[7] = 2;
                w[9] = node.into();
                data = text.into_bytes();
            }
            Event::Back => w[7] = 3,
            Event::DismissModal { modal_root_visit } => {
                w[7] = 4;
                w[12] = modal_root_visit;
            }
            Event::Clock { by_ms } => {
                w[7] = 5;
                w[22] = by_ms.is_some() as u64;
                w[12] = by_ms.unwrap_or_default().to_bits();
            }
            Event::Scroll {
                node,
                motion,
                position,
            } => {
                w[7] = 6;
                w[9] = node.into();
                (w[11], w[12]) = match motion {
                    ScrollMotion::Start => (0, 0),
                    ScrollMotion::End => (1, 0),
                    ScrollMotion::By(v) => (2, v.to_bits()),
                    ScrollMotion::Offset(v) => (3, v.to_bits()),
                };
                if let Some(p) = position {
                    w[13] = 1;
                    w[14] = p.offset.to_bits();
                    w[15] = p.maximum.to_bits();
                }
            }
            Event::Observed { record: r, value } => {
                w[7] = 7;
                w[8..12].copy_from_slice(&[
                    r.revision,
                    r.node.into(),
                    r.generation.into(),
                    r.kind.into(),
                ]);
                w[16..22].copy_from_slice(&[
                    r.session,
                    r.node_generation.into(),
                    r.interaction.into(),
                    r.phase.into(),
                    r.value_offset.into(),
                    r.value_count.into(),
                ]);
                data = value;
            }
            #[cfg(exact_native)]
            Event::Native {
                target: t,
                kind,
                request,
                value,
            } => {
                w[7..13].copy_from_slice(&[
                    8,
                    t.revision,
                    t.node.into(),
                    t.generation.into(),
                    kind as u64,
                    request,
                ]);
                data = value.into_bytes();
            }
            #[cfg(exact_native)]
            Event::Submit { target: t } => {
                w[7..11].copy_from_slice(&[9, t.revision, t.node.into(), t.generation.into()])
            }
            Event::Shown { .. } => unreachable!(),
        }
        let s = self.store.get_mut();
        let width = i32::MAX as u32;
        #[cfg(test)]
        let width = if std::env::var_os("AIM_TINY_PARTS").is_some() {
            3
        } else {
            width
        };
        let mut handles = Handles {
            stamp,
            ..Default::default()
        };
        let (mut bytes, mut layers) = (&data[..], &chain[..]);
        if !s
            .inline_payload(0, bytes.len() as u64, layers.len() as u64, width)
            .unwrap()
        {
            while !bytes.is_empty() || !layers.is_empty() {
                let n = s.part(0, bytes.len() as u64, width).unwrap() as usize;
                let m = s.part(0, layers.len() as u64, width).unwrap() as usize;
                assert!(n != 0 || m != 0);
                let mut part = owner();
                assert_eq!(
                    part.get_mut()
                        .enqueue(0, &[0; 23], &bytes[..n], &layers[..m])
                        .unwrap(),
                    0
                );
                handles.parts.push(part);
                bytes = &bytes[n..];
                layers = &layers[m..];
            }
        }
        let id = s.enqueue(0, &w, bytes, layers).unwrap();
        assert_ne!(id, u32::MAX);
        if id as usize == self.handles.len() {
            self.handles.push(handles);
        } else {
            self.handles[id as usize] = handles;
        }
    }
    pub fn extend(&mut self, values: impl Iterator<Item = Pending>) {
        for v in values {
            self.push_back(v);
        }
    }
    fn read(&self, i: usize) -> Option<Pending> {
        let id = self.slot(i);
        if id == u32::MAX as usize {
            return None;
        }
        let mut s = self.store.borrow_mut();
        let mut w = [0u64; 25];
        assert!(s.header(0, id as u32, &mut w).unwrap());
        let mut data = vec![0; w[23] as usize];
        let mut chain = vec![0; w[24] as usize];
        assert!(s.load(0, id as u32, &mut data, &mut chain).unwrap());
        for handle in &self.handles[id].parts {
            let mut part = handle.borrow_mut();
            let mut header = [0; 25];
            assert!(part.header(0, 0, &mut header).unwrap());
            let (n, m) = (data.len(), chain.len());
            data.resize(n.checked_add(header[23] as usize).unwrap(), 0);
            chain.resize(m.checked_add(header[24] as usize).unwrap(), 0);
            assert!(part.load(0, 0, &mut data[n..], &mut chain[m..]).unwrap());
        }
        let node = w[9] as u32;
        let mut e = match w[7] {
            1 => Event::Press { node },
            2 => Event::Text {
                node,
                text: String::from_utf8(data).unwrap(),
            },
            3 => Event::Back,
            4 => Event::DismissModal {
                modal_root_visit: w[12],
            },
            5 => Event::Clock {
                by_ms: (w[22] != 0).then(|| f64::from_bits(w[12])),
            },
            6 => Event::Scroll {
                node,
                motion: match w[11] {
                    0 => ScrollMotion::Start,
                    1 => ScrollMotion::End,
                    2 => ScrollMotion::By(f64::from_bits(w[12])),
                    3 => ScrollMotion::Offset(f64::from_bits(w[12])),
                    _ => unreachable!(),
                },
                position: (w[13] != 0).then(|| ScrollPosition {
                    offset: f64::from_bits(w[14]),
                    maximum: f64::from_bits(w[15]),
                }),
            },
            7 => Event::Observed {
                record: Observation {
                    session: w[16],
                    revision: w[8],
                    generation: w[10] as u32,
                    node,
                    node_generation: w[17] as u32,
                    interaction: w[18] as u32,
                    kind: w[11] as u32,
                    phase: w[19] as u32,
                    value_offset: w[20] as u32,
                    value_count: w[21] as u32,
                },
                value: data,
            },
            #[cfg(exact_native)]
            8 => Event::Native {
                target: Target::new(w[8], node, w[10] as u32),
                kind: exact_core_scene::NativeEvent::of(w[11] as u32).unwrap(),
                request: w[12],
                value: String::from_utf8(data).unwrap(),
            },
            #[cfg(exact_native)]
            9 => Event::Submit {
                target: Target::new(w[8], node, w[10] as u32),
            },
            _ => unreachable!(),
        };
        for layer in chain.chunks_exact(2).rev() {
            e = Event::Shown {
                revision: layer[0],
                generation: layer[1] as u32,
                input: Box::new(e),
            };
        }
        Some(match w[0] {
            0 => Pending::Engine(e),
            1 => Pending::Shown(
                ShownIdentity {
                    construction: Construction {
                        session: w[1],
                        generation: w[2],
                        stamp: self.handles[id].stamp.unwrap(),
                    },
                },
                Target::new(w[3], w[4] as u32, w[5] as u32),
                e,
                #[cfg(exact_native)]
                {
                    w[6] != 0
                },
            ),
            _ => unreachable!(),
        })
    }
    pub fn front(&self) -> Option<Pending> {
        #[cfg(test)]
        if let Some((id, edited)) = &self.edited {
            if *id == self.slot(0) {
                return Some(edited.clone());
            }
        }
        self.read(0)
    }
    pub fn iter(&self) -> impl Iterator<Item = Pending> + '_ {
        (0..self.len()).map(|i| self.read(i).unwrap())
    }
    pub fn pop_front(&mut self) {
        let id = self.store.get_mut().release(0).unwrap() as usize;
        self.handles[id] = Handles::default();
        #[cfg(test)]
        if self.edited.as_ref().is_some_and(|(slot, _)| *slot == id) {
            self.edited = None;
        }
    }
    // Unmodified native fault fixtures need the two VecDeque editing
    // operations. Production has neither an editable copy nor these APIs.
    #[cfg(test)]
    pub fn swap(&mut self, a: usize, b: usize) {
        let mut items: Vec<_> = self.iter().collect();
        items.swap(a, b);
        while !self.is_empty() {
            self.pop_front();
        }
        self.extend(items.into_iter());
    }
    #[cfg(test)]
    pub fn back_mut(&mut self) -> Option<&mut Pending> {
        let i = self.len().checked_sub(1)?;
        self.edited = Some((self.slot(i), self.read(i)?));
        Some(&mut self.edited.as_mut().unwrap().1)
    }
}
