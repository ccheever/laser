use crate::{
    k,
    queue::{price, Applied, Price, LIGHT},
    schema::SCHEMA,
};
use exact_collection::Engine;
use exact_collection_api::{
    decode_structure, encode, ApplyReply, Batch, Cut, Descriptor, Key, Record, Refusal, Size, Span,
    Ticket, Value, Wire,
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
        commit.set(Commit::Oversize(Size {
            actual: over.actual as u64,
            limit: over.limit as u64,
        }));
        StoreRefusal::BatchOutOfBounds
    })
}
pub fn error(code: u32) -> &'static str {
    match code {
        32 => "supply a valid collection batch",
        33 => "supply a source or collection ID",
        34 => "supply a source read",
        35 => "supply a collection key",
        36 => "remove trailing lookup bytes",
        37 => "supply a collection, prefix, cut and side",
        38 => "remove trailing coverage bytes",
        39 => "supply a collection and span",
        40 => "remove trailing span bytes",
        41 => "supply a page ticket",
        42 => "supply a view request identity",
        43 => "supply a nonzero projected open identity",
        44 => "supply a window demand",
        45 => "supply the presented revision",
        46 => "remove trailing frame credit bytes",
        47 => "supply a view request",
        _ => panic!("unexpected code {code}"),
    }
}
pub fn frame<T: Record>(schema: &Descriptor<'_>, value: &T) -> Result<Vec<u8>, ()> {
    let mut body = Vec::new();
    value.write(&mut body).map_err(|_| ())?;
    let mut bytes = vec![0; body.len() + 2];
    let mut h = vec![0; 512 + body.len()];
    loop {
        let answer = k::ch_record_reply(
            T::TAG.into(),
            schema.collections[0].fields.len() == 1,
            &body,
            &mut bytes,
            &mut h,
        )
        .unwrap();
        match answer as u32 {
            0 => {
                bytes.truncate((answer >> 32) as usize);
                return Ok(bytes);
            }
            13 => h.resize(h.len() * 2, 0),
            _ => return Err(()),
        }
    }
}
fn request(op: u8, bytes: &[u8], text: bool, light: bool) -> (u32, [u64; 3]) {
    let mut h = vec![0; 512 + bytes.len()];
    loop {
        let action = k::ch_source(op.into(), bytes, text, light, &mut h).unwrap();
        if action != 63 {
            return (action, h[5..8].try_into().unwrap());
        }
        h.resize(h.len() * 2, 0);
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
        Engine::new(&SCHEMA, store)
            .map(Self)
            .map_err(|_| "open the collection store and load its reclaim jobs")
    }
    pub fn read(&self, op: u8, bytes: &[u8]) -> Answer {
        let (cmd, [id, _, _]) = request(op, bytes, false, false);
        let id = id as u32;
        let mut reply = Vec::new();
        match cmd {
            0 => frame(&SCHEMA, &self.0.resume(id).map_err(|e| e.remedy())?)
                .map_err(|_| "encode the resume reply"),
            1 => {
                let key = Key::read(&mut &bytes[4..]).unwrap();
                self.0
                    .lookup(id, &key)
                    .map_err(|e| e.remedy())?
                    .write(&mut reply)
                    .map_err(|_| "encode the lookup reply")?;
                Ok(reply)
            }
            4 => {
                let mut b = &bytes[4..];
                let key = Key::read(&mut b).unwrap();
                let cut = Cut::read(&mut b).unwrap();
                let before = bool::read(&mut b).unwrap();
                self.0
                    .coverage(id, &key, &cut, before)
                    .map_err(|e| e.remedy())?
                    .write(&mut reply)
                    .map_err(|_| "encode coverage")?;
                Ok(reply)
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
        let (cmd, [id, _, _]) = request(op, bytes, false, false);
        let mut engine = self.0.source_grant(grant);
        match cmd {
            5 => {
                let t = engine
                    .begin_page(id as u32, Span::read(&mut &bytes[4..]).unwrap())
                    .map_err(|e| e.remedy())?;
                Ok(Some(
                    frame(&SCHEMA, &t).map_err(|_| "encode the page ticket")?,
                ))
            }
            6 => {
                engine
                    .cancel_page(&decode_structure::<Ticket>(bytes).unwrap())
                    .map_err(|e| e.remedy())?;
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
        let (mut cmd, [source, seq, _]) =
            request(APPLY, bytes, schema.collections[0].fields.len() == 1, light);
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
                    let tag = match self.0.source_grant(grant).fits_packet(&input, LIGHT) {
                        Ok(true) => 0,
                        Ok(false) => 1,
                        Err(Refusal::Busy) => 2,
                        Err(e) => {
                            reply = Some(ApplyReply::Refused(e));
                            3
                        }
                    };
                    k::ch_apply(cmd, tag, 0).unwrap()
                }
                2 => {
                    let input = decode_structure::<Batch>(bytes).unwrap();
                    let result = self.0.source_grant(grant).apply(&input);
                    let tag = match result {
                        ApplyReply::Refused(Refusal::Busy) => 2,
                        ApplyReply::Refused(Refusal::HostFailure) => 4,
                        _ => 0,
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
                    k::ch_apply(cmd, tag, commit).unwrap()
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
                        16 | 21 => {
                            frame(schema, &reply.unwrap()).map_err(|_| "encode the apply reply")
                        }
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
        self.0.end_grant(grant)
    }
    pub fn coverage(&self, b: &[u8]) -> Answer {
        self.read(4, b)
    }
    pub fn begin_page(&mut self, g: u64, b: &[u8]) -> Answer {
        self.page(g, 5, b).map(Option::unwrap)
    }
    pub fn cancel_page(&mut self, g: u64, b: &[u8]) -> Result<(), &'static str> {
        self.page(g, 6, b).map(|_| ())
    }
}
