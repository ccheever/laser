use super::*;
use exact_game_host::MAX_RECORD_BYTES;
use exact_game_session::{
    PublicationReader,
    core::{Data, Publication, data::Shape},
};
pub struct Field(&'static str, Shape);
impl Field {
    pub fn of<T: Data>(p: Publication<T>) -> Self {
        let (name, shape) = p.shape();
        Self(name, shape)
    }
}
// Serialize the foreign Shape without deciding which variants can be printed.
#[derive(Default)]
struct Schema {
    words: Vec<u32>,
    names: Vec<u8>,
}
impl Schema {
    fn head(&mut self, name: &str, kind: u32, n: u32, payload: u32) -> Result<usize, Refusal> {
        let i = self.words.len();
        let start = room(0, self.names.len())?;
        let end = room(self.names.len(), name.len())?;
        let next = room(i, 6)?;
        self.names.extend(name.as_bytes());
        self.words.extend([kind, next, n, start, end, payload]);
        Ok(i)
    }
    fn pack(&mut self, name: &str, s: &Shape) -> Result<(), Refusal> {
        use Shape::*;
        let (tag, n) = match s {
            Bool => (0, 0),
            U8 => (1, 0),
            U16 => (2, 0),
            U32 => (3, 0),
            U64 => (4, 0),
            I8 => (5, 0),
            I16 => (6, 0),
            I32 => (7, 0),
            I64 => (8, 0),
            F32 => (9, 0),
            F64 => (10, 0),
            Str(_) => (11, 0),
            Seq(..) => (12, 0),
            Array(_, n) => (13, *n),
            Option(_) => (14, 0),
            Record(r) => (15, room(0, r.fields.len())?),
            Enum(e) => (16, room(0, e.variants.len())?),
        };
        let i = self.head(name, tag, n, 0)?;
        match s {
            Seq(item, _) | Array(item, _) | Option(item) => self.pack("", item)?,
            Record(r) => {
                for f in &r.fields {
                    self.pack(f.name, &f.shape)?
                }
            }
            Enum(e) => {
                for v in &e.variants {
                    self.head(v.name, 17, v.tag, room(0, v.fields.len())?)?;
                }
            }
            _ => (),
        }
        self.words[i + 1] = room(0, self.words.len())?;
        Ok(())
    }
}
#[derive(Default, Clone)]
pub(super) struct Values {
    state: [u64; 4],
    rows: Vec<u32>,
    data: Vec<u8>,
}
#[derive(Default)]
pub(super) struct Publications {
    fields: Vec<(&'static str, Schema)>,
    keys: Vec<u8>,
    reader: PublicationReader,
    invalid: bool,
    values: Values,
}
impl Publications {
    pub(super) fn new(fields: impl IntoIterator<Item = Field>) -> Self {
        Self::try_new(fields).unwrap_or_else(|_| Self {
            invalid: true,
            ..Self::default()
        })
    }
    fn valid(&self) -> Result<(), Refusal> {
        if self.invalid {
            return Err(err("hosted storage exceeds the 32-bit slice limit"));
        }
        Ok(())
    }
    fn try_new(fields: impl IntoIterator<Item = Field>) -> Result<Self, Refusal> {
        let mut p = Self::default();
        for Field(name, shape) in fields {
            let mut schema = Schema::default();
            schema.pack("", &shape)?;
            let formed = hw_formed(&schema.words, &schema.names).unwrap();
            let start = room(0, p.keys.len())?;
            room(p.keys.len(), name.len())?;
            p.keys.extend(name.as_bytes());
            let rows = &mut p.values.rows;
            let used = rows.len();
            rows.resize(room(used, 12)? as usize, 0);
            let end = hw_declare(
                rows,
                room(0, used)?,
                &p.keys,
                start,
                room(0, p.fields.len())?,
                formed,
            )
            .unwrap();
            rows.truncate(end as usize);
            p.fields.push((name, schema));
        }
        let rows = &mut p.values.rows;
        let used = hw_index(rows, &p.keys).unwrap();
        rows.truncate(used as usize);
        Ok(p)
    }
    pub(super) fn whole(&mut self) {
        hw_publish(&mut self.values.state, true).unwrap();
    }
    pub(super) fn snapshot(&self) -> Result<Vec<u8>, Refusal> {
        self.valid()?;
        let mut buf = vec![0; MAX_RECORD_BYTES];
        let n = hw_object(&self.values.rows, &self.keys, &self.values.data, &mut buf).unwrap();
        if n == u32::MAX {
            return Err(err("shorten the saved publication record"));
        }
        buf.truncate(n as usize);
        Ok(buf)
    }
    pub(super) fn snapshot_in(&self, b: &[u8]) -> Result<Values, Refusal> {
        self.valid()?;
        room(0, b.len())?;
        let mut staged = self.values.clone();
        let mut key = vec![0; MAX_RECORD_BYTES];
        let mut stack = vec![0; MAX_RECORD_BYTES];
        if !hw_snapshot(
            &mut staged.state,
            &mut staged.rows,
            &self.keys,
            b,
            &mut stack,
            &mut key,
        )
        .unwrap()
        {
            return Err(err("invalid saved publication record; keep it aside"));
        }
        staged.data = b.to_vec();
        Ok(staged)
    }
    pub(super) fn restore(&mut self, v: Values) {
        self.values = v;
    }
    pub(super) fn poll(
        &mut self,
        s: &mut Session,
        out: &mut String,
    ) -> Result<RecordAnswer, Refusal> {
        self.valid()?;
        let Values { state, rows, data } = &mut self.values;
        let arrived = s.arrived();
        let requests = hw_sync(state, rows, arrived).unwrap();
        if requests & 1 != 0 {
            s.read(|sim| {
                let mut i = hw_retained(rows, 0).unwrap();
                while i != u32::MAX {
                    let exists = sim
                        .looks()
                        .has_publication(self.fields[rows[i as usize + 2] as usize].0);
                    hw_retain(state, rows, i, exists).unwrap();
                    i = hw_retained(rows, i / 12 + 1).unwrap();
                }
            })
            .map_err(sr)?;
        }
        let mut refused = Vec::new();
        if requests & 2 != 0 {
            let mut scratch = vec![];
            s.take_publications(&mut self.reader, &mut |c| {
                let name = c.name();
                if let Err(e) = room(0, name.len()) {
                    refused.push(e);
                    return;
                }
                let i = hw_find(rows, &self.keys, name.as_bytes()).unwrap();
                match hw_change(rows, i, c.value().is_some() as u32, 0, 0).unwrap() {
                    0 => return,
                    1 => {
                        refused.push(Refusal(format!(
                            "{name} has no plain form; publish a record of named plain fields"
                        )));
                        return;
                    }
                    _ => (),
                }
                let value = c.value().unwrap();
                if let Some(why) = value.refusal() {
                    hw_change(rows, i, 2, 0, 0).unwrap();
                    refused.push(Refusal(format!(
                        "{name}.{} exceeds its plain value bound; shorten or correct the value",
                        why.0
                    )));
                    return;
                }
                let shape = &self.fields[rows[i as usize + 2] as usize].1;
                scratch.resize(MAX_RECORD_BYTES, 0u8);
                let mut stack = vec![0; shape.words.len()];
                if let Err(e) = room(0, value.bytes().len()) {
                    hw_change(rows, i, 2, 0, 0).unwrap();
                    refused.push(e);
                    return;
                }
                let n = hw_plain(
                    &shape.words,
                    &shape.names,
                    value.bytes(),
                    &mut stack,
                    &mut scratch,
                )
                .unwrap();
                if n == u32::MAX {
                    hw_change(rows, i, 2, 0, 0).unwrap();
                    refused.push(Refusal(format!(
                        "{name} cannot be represented as bounded JSON; shorten or correct the value"
                    )));
                    return;
                }
                let end = match room(data.len(), n as usize) {
                    Ok(end) => end,
                    Err(e) => {
                        hw_change(rows, i, 2, 0, 0).unwrap();
                        refused.push(e);
                        return;
                    }
                };
                hw_change(rows, i, 3, end - n, n).unwrap();
                data.extend(&scratch[..n as usize]);
            })
            .map_err(sr)?;
        }
        let mut errors = vec![0; self.fields.len()];
        let n = hw_poll(state, rows, data, &mut errors, arrived).unwrap();
        for &id in &errors[..n as usize] {
            refused.push(Refusal(format!(
                "{} exceeds the whole record bound; shorten its value",
                self.fields[id as usize].0
            )));
        }
        let live = hw_live_bytes(rows).unwrap() as usize;
        if live != data.len() {
            let mut next = vec![0; live];
            assert_eq!(hw_compact(rows, data, &mut next).unwrap() as usize, live);
            *data = next;
        }
        let mut staged = *state;
        let sequence = match hw_publish(&mut staged, false).unwrap() {
            0 => None,
            1 => {
                *out = String::from_utf8(self.snapshot()?).unwrap();
                self.values.state = staged;
                Some(staged[1])
            }
            _ => return Err(err("record sequence exhausted; remount")),
        };
        Ok(RecordAnswer { sequence, refused })
    }
}
