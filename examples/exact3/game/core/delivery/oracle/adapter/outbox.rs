use crate::gc;

pub(super) fn checked(r: gc::GDReader) -> Result<gc::GDReader, DecodeError> {
    match r.code {
        0..=2 => decode_status(r.code, r.at, r.why).map(|_| r),
        5 => Err(DecodeError::UnknownVariant {
            ty: r.ty,
            tag: r.tag,
        }),
        6 => Err(DecodeError::TooLong {
            capacity: r.at as usize,
            len: r.why as usize,
        }),
        code => panic!("delivery status {code}"),
    }
}

fn decode_status(code: u32, at: u32, why: u32) -> Result<(), DecodeError> {
    let at = at as usize;
    match code {
        0 => Ok(()),
        1 => Err(DecodeError::End { at }),
        2 => Err(DecodeError::Invalid {
            at,
            what: match why {
                1 => "a bool",
                2 => "a length within the bytes",
                3 => "a count within the bytes",
                4 => "UTF-8",
                5 => "the end of the value",
                9 => "a growing list whose items encode to at least one byte",
                _ => "valid shape",
            },
        }),
        code => panic!("delivery decode status {code}"),
    }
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
    fn bytes(&self, count: u32, end: u32) -> Vec<u8> {
        let mut dst = vec![0; end as usize + 4];
        assert!(gc::gc_delivery_list(&self.data, count, end, &mut dst).unwrap());
        dst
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

// Short-lived exchange buffers for the portable K entry points. The
// session owns all live state, including the row index and cue cache.
struct Image {
    s: gc::GcOutbox,
    m: Stream,
    c: Stream,
}

pub(crate) struct Outbox(std::cell::RefCell<crate::pending::host::Session>);

impl std::fmt::Debug for Outbox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Outbox")
            .field("messages", &self.messages())
            .field("cues", &self.cues())
            .field("digest", &self.digest())
            .finish()
    }
}

impl Default for Outbox {
    fn default() -> Self {
        let mut session = crate::pending::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        assert!(session.r#start(0).unwrap());
        Self(std::cell::RefCell::new(session))
    }
}

impl Clone for Outbox {
    fn clone(&self) -> Self {
        let mut image = self.image();
        image.s = gc::gc_outbox_snapshot(&image.s).unwrap();
        Self::from_image(image)
    }
}

impl PartialEq for Outbox {
    fn eq(&self, b: &Self) -> bool {
        let a = self.image();
        let b = b.image();
        gc::gc_outbox_equal(&a.s, &b.s, &a.m.data, &a.c.data, &b.m.data, &b.c.data).unwrap()
    }
}
impl Eq for Outbox {}

impl Outbox {
    pub fn digest(&self) -> u64 {
        self.0.borrow_mut().r#digest(0).unwrap()
    }

    fn image(&self) -> Image {
        let mut host = self.0.borrow_mut();
        let mut words = [0; 5];
        assert!(host.r#describe(0, &mut words).unwrap());
        let mut s = gc::gc_outbox_new().unwrap();
        s.digest = words[0];
        s.messages = words[1] as u32;
        s.cues = words[2] as u32;
        s.message_end = words[3] as u32;
        s.cue_end = words[4] as u32;
        let mut read = |cue, count, end| {
            let mut data = vec![0; end];
            let mut rows = vec![0; count];
            assert!(host.r#read(0, cue, &mut data, &mut rows).unwrap());
            Stream { data, rows }
        };
        Image {
            s,
            m: read(false, s.messages as usize, s.message_end as usize),
            c: read(true, s.cues as usize, s.cue_end as usize),
        }
    }

    fn install(&mut self, Image { s, m, c }: Image) {
        let host = self.0.get_mut();
        assert!(host
            .r#install(
                0,
                false,
                &m.data[..s.message_end as usize],
                &m.rows[..s.messages as usize],
                s.digest
            )
            .unwrap());
        assert!(host
            .r#install(
                0,
                true,
                &c.data[..s.cue_end as usize],
                &c.rows[..s.cues as usize],
                s.digest
            )
            .unwrap());
    }

    fn from_image(image: Image) -> Self {
        let mut out = Self::default();
        out.install(image);
        out
    }

    pub fn message(&mut self, message: Message) {
        assert!(self
            .0
            .get_mut()
            .r#message(
                0,
                message.tick.0,
                message.topic.as_bytes(),
                &message.payload
            )
            .unwrap());
    }

    pub fn cue(
        &mut self,
        (tick, kind, source): (Tick, u64, Option<Entity>),
        payload: Vec<u8>,
        ((scan, search), steps): ((bool, bool), &mut u64),
    ) -> CueKey {
        let entity = source.unwrap_or_default();
        let mut reply = [0; 2];
        assert!(self
            .0
            .get_mut()
            .r#cue(
                0,
                tick.0,
                kind,
                source.is_some(),
                entity.index,
                entity.generation,
                &payload,
                cfg!(debug_assertions),
                scan,
                search,
                &mut reply
            )
            .unwrap());
        *steps += reply[1];
        CueKey {
            tick,
            kind,
            source,
            n: reply[0] as u32,
        }
    }
    pub fn take(&mut self, confirmed: u64) -> (Vec<Message>, Vec<Cue>) {
        let mut image = self.image();
        let cut = gc::gc_outbox_confirmed(
            &image.s,
            &image.m.data,
            &image.c.data,
            &image.m.rows,
            &image.c.rows,
            confirmed,
            false,
        )
        .unwrap();
        let mut m = vec![0; cut.message_bytes as usize + 4];
        let mut c = vec![0; cut.cue_bytes as usize + 4];
        image.s = gc::gc_outbox_take(
            &image.s,
            &mut image.m.data,
            &mut image.c.data,
            &mut image.m.rows,
            &mut image.c.rows,
            confirmed,
            &mut m,
            &mut c,
        )
        .unwrap();
        assert_eq!(image.s.status, 0);
        self.install(image);
        (
            project_messages(&m, cut.messages),
            project_cues(&c, cut.cues),
        )
    }
    pub fn discard(&mut self, confirmed: u64) {
        let mut image = self.image();
        image.s = gc::gc_outbox_discard(
            &image.s,
            &mut image.m.data,
            &mut image.c.data,
            &mut image.m.rows,
            &mut image.c.rows,
            confirmed,
        )
        .unwrap();
        self.install(image);
    }
    pub fn messages(&self) -> Vec<Message> {
        let image = self.image();
        project_messages(
            &image.m.bytes(image.s.messages, image.s.message_end),
            image.s.messages,
        )
    }
    pub fn cues(&self) -> Vec<Cue> {
        let image = self.image();
        project_cues(&image.c.bytes(image.s.cues, image.s.cue_end), image.s.cues)
    }
    pub fn open(&mut self, messages: &[u8], cues: &[u8], digest: u64) -> Result<(), DecodeError> {
        let (m, mr) = Stream::open(messages, false)?;
        let (c, cr) = Stream::open(cues, true)?;
        let s = gc::gc_outbox_open(&mr, &cr, digest).unwrap();
        assert_eq!(s.status, 0);
        *self = Self::from_image(Image { s, m, c });
        Ok(())
    }
}
