use crate::{
    k,
    queue::{price, Applied, Price, LIGHT},
    schema::SCHEMA,
};
use exact_collection::Engine;
use exact_collection_api::{
    decode_structure, encode, ApplyReply, Batch, Coverage, Cut, Descriptor, Key, Record, Refusal,
    Size, Span, Ticket, Value, Wire,
};
use exact_store_api::{Batch as StoreBatch, Refusal as StoreRefusal, Store};
use std::cell::Cell;

pub const RESUME: u8 = 0;
pub const LOOKUP: u8 = 1;
pub const APPLY: u8 = 2;
pub type Answer = Result<Vec<u8>, &'static str>;
#[derive(Default)]
pub enum Commit {
    #[default]
    None,
    Accepted(usize),
    Oversize(Size),
}
pub trait SourceStore: Store {
    fn take_commit(&self) -> Commit;
}
pub struct Source<S: SourceStore>(pub Engine<'static, S>);

pub fn batch_price(batch: &StoreBatch, commit: &Cell<Commit>) -> Result<Price, StoreRefusal> {
    price(
        batch
            .entries()
            .map(|(key, value)| (key.len(), value.map_or(0, <[u8]>::len))),
    )
    .map_err(|over| {
        let mut words = [0; 3];
        let status =
            k::ch_batch_result(true, over.actual as u64, over.limit as u64, &mut words).unwrap();
        assert_eq!((status, words[0]), (3, 2));
        commit.set(Commit::Oversize(Size {
            actual: words[1],
            limit: words[2],
        }));
        StoreRefusal::BatchOutOfBounds
    })
}
pub fn error(code: u32) -> &'static str {
    // The Rust signature needs a static borrow. Use the K source literals
    // as immutable backing for the bytes returned by this invocation.
    const TEXT: &str = concat!(
        include_str!(concat!(env!("CH_ROOT"), "/reason.lsrk")),
        include_str!(concat!(
            env!("CH_ROOT"),
            "/vendor/collection-api/remedy.lsrk"
        )),
    );
    let mut bytes = [0; 128];
    let n = k::ch_reason(code, &mut bytes).unwrap() as usize;
    assert_ne!(n, 0);
    let text = std::str::from_utf8(&bytes[..n]).unwrap();
    let start = TEXT.find(text).expect("unknown K literal");
    &TEXT[start..start + n]
}
fn refusal(e: Refusal) -> u32 {
    let mut tag = Vec::new();
    e.write(&mut tag).unwrap();
    tag[0] as u32
}
fn remedy(e: Refusal) -> &'static str {
    error(64 + refusal(e))
}
pub(crate) fn capacity(n: usize, extra: usize) -> usize {
    n.saturating_add(extra).min(u32::MAX as usize)
}
pub(crate) fn grow<T: Default + Clone>(buffer: &mut Vec<T>) {
    let next = capacity(buffer.len(), buffer.len());
    assert!(next > buffer.len(), "K slice capacity exhausted");
    buffer.resize(next, T::default());
}
fn bare(cmd: u32, present: bool, shape: u32, version: u32, fields: &[u8]) -> Answer {
    let mut bytes = vec![0; capacity(fields.len(), 13)];
    let mut h = vec![0; capacity(fields.len(), 512)];
    loop {
        let r = k::ch_bare(cmd, present, shape, version, fields, &mut bytes, &mut h).unwrap();
        match r as u32 {
            0 => {
                bytes.truncate((r >> 32) as usize);
                return Ok(bytes);
            }
            13 => grow(&mut h),
            61 => grow(&mut bytes),
            code => return Err(error(code)),
        }
    }
}
fn catalog(schema: &Descriptor<'_>) -> Vec<u32> {
    // Only explicit caller descriptors need marshalling. SCHEMA is the
    // static identity used to construct the external Rust Engine.
    if std::ptr::eq(schema, &SCHEMA) {
        let mut words = vec![0; 24];
        let n = k::ch_schema(&mut words, false).unwrap() as usize;
        assert_ne!(n, 0);
        words.truncate(n);
        return words;
    }
    let mut spec = vec![schema.collections.len() as u32];
    for c in schema.collections {
        spec.extend([
            c.id,
            c.holding as u32,
            c.shape as u32,
            c.version as u32,
            c.prefix_len as u32,
            c.fields.len() as u32,
        ]);
        for f in c.fields {
            spec.extend([
                f.number as u32,
                f.scalar as u32 + 1,
                f.nullable as u32,
                f.apart.is_some() as u32,
            ]);
        }
        spec.push(c.primary.len() as u32);
        spec.extend(c.primary.iter().map(|&v| v as u32));
        spec.push(c.order.len() as u32);
        for o in c.order {
            spec.extend([o.field as u32, o.descending as u32]);
        }
    }
    spec.push(schema.sources.len() as u32);
    for s in schema.sources {
        spec.extend([s.id, s.collections.len() as u32]);
        spec.extend(s.collections);
    }
    spec
}

pub fn frame<T: Record>(schema: &Descriptor<'_>, value: &T) -> Result<Vec<u8>, ()> {
    let spec = catalog(schema);
    let mut body = Vec::new();
    value.write(&mut body).map_err(|_| ())?;
    let mut bytes = vec![0; capacity(body.len(), 2)];
    let mut h = vec![0; capacity(body.len(), 512)];
    loop {
        let answer = k::ch_record_schema(T::TAG.into(), &spec, &body, &mut bytes, &mut h).unwrap();
        match answer as u32 {
            0 => {
                bytes.truncate((answer >> 32) as usize);
                return Ok(bytes);
            }
            13 => grow(&mut h),
            _ => return Err(()),
        }
    }
}
fn request(bytes: &[u8], decode: impl Fn(&mut [u64]) -> u32) -> (u32, [u64; 3]) {
    let mut h = vec![0; capacity(bytes.len(), 512)];
    loop {
        let action = decode(&mut h);
        if action != 63 {
            return (action, h[5..8].try_into().unwrap());
        }
        grow(&mut h);
    }
}
fn synth(action: u32, a: u64, b: u64) -> Answer {
    let mut bytes = vec![0; 20];
    let n = k::ch_reply(action, a, b, &mut bytes).unwrap();
    assert!(n > 0);
    bytes.truncate(n as usize);
    Ok(bytes)
}
impl<S: SourceStore> Source<S> {
    pub fn open(store: S) -> Result<Self, &'static str> {
        let engine = Engine::new(&SCHEMA, store);
        let status = k::ch_lifetime(24, 1, engine.is_ok(), 0).unwrap();
        if status != 0 {
            return Err(error(status));
        }
        Ok(Self(engine.expect("K accepted a failed open")))
    }
    pub fn read(&self, op: u8, bytes: &[u8]) -> Answer {
        let (cmd, [id, _, _]) = request(bytes, |h| k::ch_read(op.into(), bytes, h).unwrap());
        let id = id as u32;
        let mut reply = Vec::new();
        match cmd {
            0 => frame(&SCHEMA, &self.0.resume(id).map_err(remedy)?).map_err(|_| error(52)),
            1 => {
                let key = Key::read(&mut &bytes[4..]).unwrap();
                match self.0.lookup(id, &key).map_err(remedy)? {
                    None => bare(cmd, false, 0, 0, &[]),
                    Some(row) => {
                        row.fields.write(&mut reply).map_err(|_| error(53))?;
                        bare(cmd, true, row.shape, row.version, &reply)
                    }
                }
            }
            _ => Err(error(cmd)),
        }
    }
    pub fn page(
        &mut self,
        grant: u64,
        op: u8,
        bytes: &[u8],
    ) -> Result<Option<Vec<u8>>, &'static str> {
        let (cmd, [id, _, _]) = request(bytes, |h| {
            k::ch_source(op.into(), bytes, false, false, h).unwrap()
        });
        let mut engine = self.0.source_grant(grant);
        match cmd {
            5 => {
                let t = engine
                    .begin_page(id as u32, Span::read(&mut &bytes[4..]).unwrap())
                    .map_err(remedy)?;
                Ok(Some(frame(&SCHEMA, &t).map_err(|_| error(55))?))
            }
            6 => {
                engine
                    .cancel_page(&decode_structure::<Ticket>(bytes).unwrap())
                    .map_err(remedy)?;
                Ok(None)
            }
            _ => Err(error(cmd)),
        }
    }
    pub fn apply(
        &mut self,
        grant: u64,
        bytes: &[u8],
        light: bool,
        uncertain: &mut bool,
    ) -> Applied<Answer> {
        self.apply_with_schema(&SCHEMA, grant, bytes, light, uncertain)
    }
    fn apply_with_schema(
        &mut self,
        schema: &Descriptor<'_>,
        grant: u64,
        bytes: &[u8],
        light: bool,
        uncertain: &mut bool,
    ) -> Applied<Answer> {
        let spec = catalog(schema);
        let (mut cmd, [source, seq, _]) = request(bytes, |h| {
            k::ch_batch_schema(&spec, bytes, light, h).unwrap()
        });
        let mut reply = None;
        let mut packet = None;
        let (mut a, mut b) = (0, 0);
        loop {
            cmd = match cmd {
                13 => {
                    let head = self
                        .0
                        .source_grant(grant)
                        .repeated_head(source as u32, seq)
                        .ok()
                        .flatten();
                    a = head.unwrap_or(0);
                    k::ch_apply(cmd, head.is_some() as u32, 0).unwrap()
                }
                14 => {
                    let input = decode_structure::<Batch>(bytes).unwrap();
                    let (variant, tag) = match self.0.source_grant(grant).fits_packet(&input, LIGHT)
                    {
                        Ok(true) => (0, 0),
                        Ok(false) => (1, 0),
                        Err(e) => {
                            reply = Some(ApplyReply::Refused(e));
                            (2, refusal(e))
                        }
                    };
                    k::ch_applied(cmd, variant, tag, 0).unwrap()
                }
                2 => {
                    let input = decode_structure::<Batch>(bytes).unwrap();
                    let result = self.0.source_grant(grant).apply(&input);
                    let (variant, tag) = match result {
                        ApplyReply::Refused(e) => (2, refusal(e)),
                        _ => (0, 0),
                    };
                    reply = Some(result);
                    let commit = match self.0.store().take_commit() {
                        Commit::None => 0,
                        Commit::Accepted(n) => {
                            packet = Some(n);
                            1
                        }
                        Commit::Oversize(size) => {
                            a = size.actual;
                            b = size.limit;
                            2
                        }
                    };
                    k::ch_applied(cmd, variant, tag, commit).unwrap()
                }
                17 => return Applied::Deferred,
                18 => return Applied::Busy(synth(cmd, a, b)),
                _ => {
                    let result = match cmd {
                        19 | 22 => synth(cmd, a, b),
                        20 => {
                            *uncertain = true;
                            synth(cmd, a, b)
                        }
                        16 | 21 => frame(schema, &reply.unwrap()).map_err(|_| error(56)),
                        _ => Err(error(cmd)),
                    };
                    return Applied::Answer {
                        reply: result,
                        packet: if cmd == 21 { packet } else { None },
                    };
                }
            };
        }
    }
}
#[cfg(test)]
mod tests {
    include!(env!("SOURCE_CASES"));
}
impl<S: SourceStore> Source<S> {
    pub fn engine(&mut self) -> &mut Engine<'static, S> {
        &mut self.0
    }
    pub fn end_grant(&mut self, grant: u64) {
        match k::ch_lifetime(26, 0, true, 0).unwrap() {
            26 => self.0.end_grant(grant),
            0 => (),
            _ => unreachable!(),
        }
    }
    pub fn reclaim(&mut self) -> (Result<bool, Refusal>, bool) {
        let more = self.0.reclaim();
        let kind = match k::ch_lifetime(27, 1, more.is_ok(), 0).unwrap() {
            28 => match self.0.store().take_commit() {
                Commit::None => 0,
                Commit::Accepted(_) => 1,
                Commit::Oversize(_) => 2,
            },
            _ => unreachable!(),
        };
        (
            more,
            k::ch_lifetime(27, 2, more.is_ok(), kind).unwrap() == 1,
        )
    }
    pub fn coverage(&self, bytes: &[u8]) -> Answer {
        let (cmd, [id, _, _]) =
            request(bytes, |h| k::ch_source(4, bytes, false, false, h).unwrap());
        let id = id as u32;
        match cmd {
            4 => {
                let mut b = &bytes[4..];
                let key = Key::read(&mut b).unwrap();
                let cut = Cut::read(&mut b).unwrap();
                let before = bool::read(&mut b).unwrap();
                let state = self.0.coverage(id, &key, &cut, before).map_err(remedy)?;
                bare(cmd, matches!(state, Coverage::Loaded), 0, 0, &[])
            }
            _ => Err(error(cmd)),
        }
    }
    pub fn begin_page(&mut self, g: u64, b: &[u8]) -> Answer {
        self.page(g, 5, b).map(Option::unwrap)
    }
    pub fn cancel_page(&mut self, g: u64, b: &[u8]) -> Result<(), &'static str> {
        self.page(g, 6, b).map(|_| ())
    }
}
