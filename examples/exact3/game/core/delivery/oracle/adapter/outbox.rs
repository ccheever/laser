use crate::gc;

fn checked(r: gc::GDReader) -> Result<gc::GDReader, DecodeError> {
    let at = r.at as usize;
    match r.code {
        0 => Ok(r),
        1 => Err(DecodeError::End { at }),
        2 => Err(DecodeError::Invalid {
            at,
            what: match r.why {
                1 => "a bool",
                2 => "a length within the bytes",
                3 => "a count within the bytes",
                4 => "UTF-8",
                5 => "the end of the value",
                9 => "a growing list whose items encode to at least one byte",
                _ => "valid shape",
            },
        }),
        5 => Err(DecodeError::UnknownVariant {
            ty: r.ty,
            tag: r.tag,
        }),
        6 => Err(DecodeError::TooLong {
            capacity: at,
            len: r.why as usize,
        }),
        code => panic!("delivery status {code}"),
    }
}

fn materialize<T: Data>(payload: &[u8], cue: bool) -> Result<T, DecodeError> {
    let mut shape = data::Writer::new();
    // A growing unit list has a decoder but its Shape builder asserts
    // positive element width in debug. Supply the missing declaration
    // explicitly. K checks both the prefix and the progress condition.
    let schema = if std::any::type_name::<T>() == std::any::type_name::<Vec<()>>() {
        data::Shape::Seq(Box::new(<()>::shape()), data::Cap::NONE)
    } else {
        T::shape()
    };
    let mut caps = Vec::new();
    capacities(&schema, &mut caps);
    schema.encode(&mut shape);
    let shape = shape.as_bytes();
    let words = u32::try_from(shape.len())
        .ok()
        .and_then(|n| n.checked_mul(8))
        .expect("delivery shape exceeds the portable node budget");
    let mut nodes = vec![0; words as usize];
    let read = if cue {
        gc::gc_cue_value
    } else {
        gc::gc_message_value
    };
    let r = checked(read(shape, payload, &caps, &mut nodes).unwrap())?;
    // The Rust declaration projects the admitted bytes to its concrete T.
    T::decode(&mut data::Reader::new(&payload[..r.written as usize]))
}

#[derive(Debug, Default)]
struct Stream {
    data: Vec<u8>,
    rows: Vec<u32>,
}

fn project_messages(src: &[u8], count: u32) -> Vec<Message> {
    let mut at = 4;
    let rows = (0..count)
        .map(|_| {
            let r = gc::gc_delivery_row(src, at, false).unwrap();
            at = r.end;
            Message {
                tick: Tick(r.tick),
                topic: String::from_utf8(
                    src[r.topic as usize..(r.topic + r.length) as usize].to_vec(),
                )
                .unwrap(),
                payload: src[r.payload as usize..r.end as usize].to_vec(),
            }
        })
        .collect();
    assert_eq!(at as usize, src.len());
    rows
}

fn project_cues(src: &[u8], count: u32) -> Vec<Cue> {
    let mut at = 4;
    let rows = (0..count)
        .map(|_| {
            let r = gc::gc_delivery_row(src, at, true).unwrap();
            at = r.end;
            Cue {
                key: CueKey {
                    tick: Tick(r.tick),
                    kind: r.kind,
                    n: r.n,
                    source: (r.present != 0).then_some(Entity {
                        index: r.index,
                        generation: r.generation,
                    }),
                },
                payload: src[r.payload as usize..r.end as usize].to_vec(),
            }
        })
        .collect();
    assert_eq!(at as usize, src.len());
    rows
}

impl Stream {
    fn reserve(&mut self, s: gc::GcOutbox) {
        self.data.resize(s.bytes as usize, 0);
        self.rows.resize(s.rows as usize, 0);
    }
    fn bytes(&self, count: u32, end: u32) -> Vec<u8> {
        let mut dst = vec![0; end as usize + 4];
        assert!(gc::gc_delivery_list(&self.data, count, end, &mut dst).unwrap());
        dst
    }
    fn snapshot(&self, count: u32, end: u32) -> Self {
        Self {
            data: self.data[..end as usize].to_vec(),
            rows: self.rows[..count as usize].to_vec(),
        }
    }
    fn open(src: &[u8], cue: bool) -> Result<(Self, gc::GDReader), DecodeError> {
        let mut stream = Self::default();
        let mut r = gc::gc_delivery_open(src, cue, &mut stream.data, &mut stream.rows).unwrap();
        if r.code == 8 {
            stream.data.resize(src.len(), 0);
            stream.rows.resize(r.tag as usize, 0);
            r = gc::gc_delivery_open(src, cue, &mut stream.data, &mut stream.rows).unwrap();
        }
        Ok((stream, checked(r)?))
    }
}

#[derive(Debug)]
pub(crate) struct Outbox {
    s: gc::GcOutbox,
    m: Stream,
    c: Stream,
    slots: Vec<u32>,
}

impl std::ops::Deref for Outbox {
    type Target = gc::GcOutbox;
    fn deref(&self) -> &Self::Target {
        &self.s
    }
}

impl Default for Outbox {
    fn default() -> Self {
        Self {
            s: gc::gc_outbox_new().unwrap(),
            m: Stream::default(),
            c: Stream::default(),
            slots: vec![],
        }
    }
}

impl Clone for Outbox {
    fn clone(&self) -> Self {
        let s = gc::gc_outbox_snapshot(&self.s).unwrap();
        Self {
            s,
            m: self.m.snapshot(s.messages, s.message_end),
            c: self.c.snapshot(s.cues, s.cue_end),
            slots: vec![],
        }
    }
}
impl PartialEq for Outbox {
    fn eq(&self, b: &Self) -> bool {
        gc::gc_outbox_equal(
            &self.s,
            &b.s,
            &self.m.data,
            &self.c.data,
            &b.m.data,
            &b.c.data,
        )
        .unwrap()
    }
}
impl Eq for Outbox {}

impl Outbox {
    pub fn message(&mut self, message: Message) {
        loop {
            let r = gc::gc_outbox_message(
                &self.s,
                &mut self.m.data,
                &mut self.m.rows,
                message.tick.0,
                message.topic.as_bytes(),
                &message.payload,
            )
            .unwrap();
            if r.status != 1 {
                assert_eq!(r.status, 0);
                self.s = r;
                return;
            }
            self.m.reserve(r);
        }
    }
    pub fn cue(
        &mut self,
        (tick, kind, source): (Tick, u64, Option<Entity>),
        payload: Vec<u8>,
        ((scan, search), steps): ((bool, bool), &mut u64),
    ) -> CueKey {
        let entity = source.unwrap_or_default();
        loop {
            let r = gc::gc_outbox_cue(
                &self.s,
                &mut self.c.data,
                &mut self.c.rows,
                &mut self.slots,
                tick.0,
                kind,
                source.is_some(),
                entity.index,
                entity.generation,
                &payload,
                cfg!(debug_assertions),
                scan,
                search,
            )
            .unwrap();
            if r.status != 1 {
                assert_eq!(r.status, 0);
                self.s = r;
                *steps += r.steps;
                return CueKey {
                    tick,
                    kind,
                    source,
                    n: r.n,
                };
            }
            self.c.reserve(r);
            self.slots.resize(r.slots as usize, 0);
        }
    }
    pub fn take(&mut self, confirmed: u64) -> (Vec<Message>, Vec<Cue>) {
        let cut = gc::gc_outbox_confirmed(
            &self.s,
            &self.m.data,
            &self.c.data,
            &self.m.rows,
            &self.c.rows,
            confirmed,
            false,
        )
        .unwrap();
        let mut m = vec![0; cut.message_bytes as usize + 4];
        let mut c = vec![0; cut.cue_bytes as usize + 4];
        self.s = gc::gc_outbox_take(
            &self.s,
            &mut self.m.data,
            &mut self.c.data,
            &mut self.m.rows,
            &mut self.c.rows,
            confirmed,
            &mut m,
            &mut c,
        )
        .unwrap();
        assert_eq!(self.s.status, 0);
        (
            project_messages(&m, cut.messages),
            project_cues(&c, cut.cues),
        )
    }
    pub fn discard(&mut self, confirmed: u64) {
        self.s = gc::gc_outbox_discard(
            &self.s,
            &mut self.m.data,
            &mut self.c.data,
            &mut self.m.rows,
            &mut self.c.rows,
            confirmed,
        )
        .unwrap();
    }
    pub fn messages(&self) -> Vec<Message> {
        project_messages(
            &self.m.bytes(self.s.messages, self.s.message_end),
            self.s.messages,
        )
    }
    pub fn cues(&self) -> Vec<Cue> {
        project_cues(&self.c.bytes(self.s.cues, self.s.cue_end), self.s.cues)
    }
    pub fn open(&mut self, messages: &[u8], cues: &[u8], digest: u64) -> Result<(), DecodeError> {
        let (m, mr) = Stream::open(messages, false)?;
        let (c, cr) = Stream::open(cues, true)?;
        let s = gc::gc_outbox_open(&mr, &cr, digest).unwrap();
        assert_eq!(s.status, 0);
        *self = Self {
            s,
            m,
            c,
            slots: vec![],
        };
        Ok(())
    }
}
