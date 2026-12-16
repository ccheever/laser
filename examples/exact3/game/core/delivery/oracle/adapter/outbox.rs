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

// One K session retains separate live and detached arenas and the
// host supplies its unique identity. These buffers only transport rows.
struct Transfer {
    s: gc::GcOutbox,
    m: Stream,
    c: Stream,
}

type Live = crate::pending::host::Session;

pub(crate) struct Outbox {
    live: std::cell::RefCell<Option<Live>>,
    history: u64,
}

// Retain at most one empty session allocation per thread. K releases
// all fourteen arenas before the storage can be reused. Session::create
// and both starts run on every new identity, including reused storage.
thread_local! {
    static EMPTY_SESSION: std::cell::Cell<Option<Live>> = const { std::cell::Cell::new(None) };
}

impl Drop for Outbox {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            if let Some(mut host) = self.live.get_mut().take() {
                host.restart();
                let _ = EMPTY_SESSION.try_with(|slot| slot.set(Some(host)));
            }
        }
    }
}

fn live(history: u64) -> Live {
    let mut session = EMPTY_SESSION
        .try_with(|slot| slot.take())
        .ok()
        .flatten()
        .unwrap_or_else(|| Live::new(1).unwrap());
    session.create(0).unwrap();
    assert!(session.r#start(0).unwrap());
    assert!(session.r#mail_start(0, history).unwrap());
    session
}

impl Transfer {
    fn read(&mut self, mail: &mut Live, prefix: bool) {
        let mut read = |cue, dst: &mut Stream| {
            let mut info = [0; 3];
            assert!(mail
                .r#mail_read(0, cue, prefix, &mut dst.data, &mut dst.rows, &mut info)
                .unwrap());
            info
        };
        let [digest, messages, m] = read(false, &mut self.m);
        let [same, cues, c] = read(true, &mut self.c);
        assert_eq!(digest, same);
        self.s.digest = digest;
        self.s.messages = messages.try_into().unwrap();
        self.s.cues = cues.try_into().unwrap();
        self.s.message_end = m.try_into().unwrap();
        self.s.cue_end = c.try_into().unwrap();
    }

    fn values(&self) -> (Vec<Message>, Vec<Cue>) {
        (
            project_messages(
                &self.m.bytes(self.s.messages, self.s.message_end),
                self.s.messages,
            ),
            project_cues(&self.c.bytes(self.s.cues, self.s.cue_end), self.s.cues),
        )
    }
}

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
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let history = NEXT
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .expect("outbox identities exhausted");
        Self {
            live: Some(live(history)).into(),
            history,
        }
    }
}

impl Clone for Outbox {
    fn clone(&self) -> Self {
        let mut image = self.image();
        image.s = gc::gc_outbox_snapshot(&image.s).unwrap();
        let mut copy = Self::default();
        copy.install(image);
        copy
    }

    fn clone_from(&mut self, source: &Self) {
        self.restore(source.image());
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
    fn host(&self) -> std::cell::RefMut<'_, Live> {
        std::cell::RefMut::map(self.live.borrow_mut(), |v| v.as_mut().unwrap())
    }

    fn host_mut(&mut self) -> &mut Live {
        self.live.get_mut().as_mut().unwrap()
    }

    pub fn digest(&self) -> u64 {
        self.host().r#digest(0).unwrap()
    }

    fn export(&self) -> Transfer {
        let mut host = self.host();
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
        Transfer {
            s,
            m: read(false, s.messages as usize, s.message_end as usize),
            c: read(true, s.cues as usize, s.cue_end as usize),
        }
    }

    // The input buffers can be reused as soon as K has captured both
    // streams. A prefix read and the remaining rows use the same loan.
    fn transfer(
        &self,
        mut buffers: Transfer,
        cut: Option<u64>,
        take: bool,
    ) -> (Transfer, Option<(Vec<Message>, Vec<Cue>)>) {
        let mut mail = self.host();
        let Transfer { s, m, c } = &buffers;
        assert!(mail
            .r#capture(
                0,
                self.history,
                s.digest,
                &m.data[..s.message_end as usize],
                &c.data[..s.cue_end as usize],
                &m.rows[..s.messages as usize],
                &c.rows[..s.cues as usize],
                cut.is_some(),
                cut.unwrap_or_default()
            )
            .unwrap());
        let prefix = take.then(|| {
            buffers.read(&mut mail, true);
            buffers.values()
        });
        buffers.read(&mut mail, false);
        assert!(mail.r#finish(0, self.history).unwrap());
        (buffers, prefix)
    }

    fn image(&self) -> Transfer {
        self.transfer(self.export(), None, false).0
    }

    pub(crate) fn checkpoint(&self) -> (Vec<u8>, Vec<u8>, u64) {
        let Transfer { s, m, c } = self.image();
        (
            m.bytes(s.messages, s.message_end),
            c.bytes(s.cues, s.cue_end),
            s.digest,
        )
    }

    fn restore(&mut self, image: Transfer) {
        // Clear the cue index even if the incoming list has the same
        // length. Keep the live allocation and detached loan generation.
        assert!(self
            .host_mut()
            .r#install(0, true, &[], &[], image.s.digest)
            .unwrap());
        self.install(image);
    }

    fn install(&mut self, Transfer { s, m, c }: Transfer) {
        let host = self.host_mut();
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

    pub fn message(&mut self, message: Message) {
        assert!(self
            .host_mut()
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
            .host_mut()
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
        let (remaining, prefix) = self.transfer(self.export(), Some(confirmed), true);
        self.install(remaining);
        prefix.unwrap()
    }
    pub fn discard(&mut self, confirmed: u64) {
        let (remaining, _) = self.transfer(self.export(), Some(confirmed), false);
        self.install(remaining);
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
        let (verified, _) = self.transfer(Transfer { s, m, c }, None, false);
        // Reset the live numbering cache even for an equal-length restore.
        // Preserve the identity, generation and arenas of this image owner.
        self.restore(verified);
        Ok(())
    }
}
