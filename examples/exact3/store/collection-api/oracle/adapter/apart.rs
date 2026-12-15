use crate::transport::{blob, list, push, read_typed, write_words, Raw, Words};
impl Raw for Summary {
    fn lower(&self, h: &mut Words) -> u64 {
        push(
            h,
            &[
                self.slot.into(),
                self.length.into(),
                u64::from_be_bytes(self.hash[..8].try_into().unwrap()),
                u64::from_be_bytes(self.hash[8..].try_into().unwrap()),
            ],
        )
    }
    fn unpack(_src: Option<&[u8]>, h: &[u64], v: u64) -> Self {
        let p = v as usize;
        let mut hash = [0; 16];
        hash[..8].copy_from_slice(&h[p + 2].to_be_bytes());
        hash[8..].copy_from_slice(&h[p + 3].to_be_bytes());
        Self {
            slot: h[p] as u32,
            length: h[p + 1] as u32,
            hash,
        }
    }
}
impl Raw for (Row, Vec<Summary>) {
    fn lower(&self, h: &mut Words) -> u64 {
        let pair = [self.0.lower(h), self.1.lower(h)];
        push(h, &pair)
    }
    fn unpack(src: Option<&[u8]>, h: &[u64], v: u64) -> Self {
        (
            Row::unpack(src, h, h[v as usize]),
            Vec::unpack(src, h, h[v as usize + 1]),
        )
    }
}
fn encode(body: &Row, apart: &[Summary], bytes: &mut Vec<u8>) -> Result<(), Invalid> {
    let mut h = Words::new(19);
    let pair = [body.lower(&mut h), list(&mut h, apart)];
    let v = push(&mut h, &pair);
    write_words(bytes, &h, v, 43)
}
fn decode(bytes: &mut &[u8]) -> Result<(Row, Vec<Summary>), Invalid> {
    read_typed(bytes, 43)
}
// K decides whether an index operation would panic. Restore observable
// writes and iterator position before unwinding through the public API.
fn bounds(code: u64, len: u64, index: u64) {
    match code {
        14 => panic!("index out of bounds: the len is {len} but the index is {index}"),
        15 => panic!("range end index {index} out of range for slice of length {len}"),
        16 => panic!("called `Option::unwrap()` on a `None` value"),
        _ => {}
    }
}
fn call(h: &mut Words, spec: &[u32], op: u32, args: &[u64]) -> u64 {
    let mut packed = [0; 5];
    for (out, &v) in packed.iter_mut().zip(args) {
        *out = u32::try_from(v).expect("storage argument exceeds the K ABI");
    }
    let top = h.len();
    h.resize(top + spec.len() * 3 + 128, 0);
    loop {
        let v = ca_boundary::ffi::ca_storage(
            op,
            u32::try_from(top).expect("storage offset"),
            spec,
            &packed,
            h,
        )
        .unwrap();
        if h[1] == 13 {
            h.resize(h.len() * 2, 0);
            continue;
        }
        h.resize(h[0] as usize, 0);
        if !matches!(op, 12 | 13 | 21 | 22) {
            bounds(h[1], h[2], h[3]);
        }
        return v.into();
    }
}
fn checked(h: &[u64]) -> Result<(), DescriptorError> {
    use DescriptorError::*;
    let id = h[2] as u32;
    Err(match h[1] {
        0 => return Ok(()),
        106 => ApartField(id, h[3] as u32),
        107 => ApartCount(id),
        113 => OwnershipChanged(id),
        114 => OpenStore(id, Refusal::lift(&[h[3], 0], 0)),
        115 => PagedOwnershipChanged(id),
        x => panic!("layout status {x}"),
    })
}
fn validate(schema: &Descriptor<'_>) -> Result<(), DescriptorError> {
    let mut h = Words::new(19);
    call(&mut h, &schema.ca_spec(), 1, &[]);
    checked(&h)
}
pub struct Layout<'a> {
    fields: &'a [u8],
    local_collection: bool,
    adopt: bool,
}
impl<'a> Layout<'a> {
    pub fn is_paged(bytes: &[u8]) -> bool {
        let mut h = Words::new(19);
        let b = push(&mut h, &[bytes.len() as u64]);
        call(&mut h, &[], 2, &[b]) != 0
    }
    pub fn read(
        schema: &Descriptor<'_>,
        collection: &Collection<'_>,
        stored: Option<&'a [u8]>,
        allow_local: bool,
    ) -> Result<Self, DescriptorError> {
        let mut h = Words::new(19);
        let p = stored.map_or(0, |b| blob(&mut h, b));
        let n = call(
            &mut h,
            &schema.ca_spec(),
            3,
            &[collection.id.into(), p, allow_local as u64],
        );
        checked(&h)?;
        Ok(Self {
            fields: &stored.unwrap_or_default()[..n as usize],
            local_collection: h[5] != 0,
            adopt: h[6] != 0,
        })
    }
    pub fn require_unmarked(&self, id: CollectionId) -> Result<(), DescriptorError> {
        let mut h = Words::new(19);
        let b = push(&mut h, &[self.fields.len() as u64]);
        call(&mut h, &[], 4, &[b, id.into()]);
        checked(&h)
    }
    pub fn edit(
        self,
        id: CollectionId,
        key: Vec<u8>,
        wanted: Option<Vec<u8>>,
        store: &dyn Access,
    ) -> Result<Option<Operation>, DescriptorError> {
        let mut h = Words::new(19);
        let spec = [1, id, 0, 0, 0, 0, 0, 0, 0, 0];
        let k = key.lower(&mut h);
        let keys = push(&mut h, &[1, k]);
        let current = blob(&mut h, self.fields);
        let desired = wanted.as_ref().map_or(0, |w| w.lower(&mut h));
        let phase = call(
            &mut h,
            &spec,
            22,
            &[
                keys,
                self.local_collection as u64,
                current,
                self.adopt as u64,
                desired,
            ],
        );
        let mut writes = Vec::new();
        serve(&mut h, phase, store, &mut writes)?;
        Ok(writes.pop())
    }
}
fn unpack_writes(h: &[u64], p: u64) -> impl Iterator<Item = (Vec<u8>, Option<Vec<u8>>)> + '_ {
    let list = p as usize;
    h[list + 1..list + 1 + h[list] as usize].iter().map(|&at| {
        let p = at as usize;
        (
            Vec::lift(h, h[p]),
            (h[p + 1] != 0).then(|| Vec::lift(h, h[p + 1])),
        )
    })
}
fn optional(h: &mut Words, values: &[Option<Vec<u8>>]) -> u64 {
    let p = push(h, &[values.len() as u64]);
    h.resize(h.len() + values.len(), 0);
    for (i, value) in values.iter().enumerate() {
        h[p as usize + 1 + i] = value.as_ref().map_or(0, |v| v.lower(h));
    }
    p
}
fn serve(
    h: &mut Words,
    mut phase: u64,
    store: &dyn Access,
    writes: &mut Vec<Operation>,
) -> Result<Option<u32>, DescriptorError> {
    while phase != 0 && h[1] == 0 {
        let mut args = [0; 3];
        if phase == 1 {
            let keys = Vec::<Vec<u8>>::lift(h, h[11]);
            let refs = keys.iter().map(Vec::as_slice).collect::<Vec<_>>();
            match store.read_many(&refs) {
                Ok(values) => args[0] = optional(h, &values),
                Err(e) => args[1] = crate::records::store_tag(e) as u64 + 1,
            }
        } else {
            let lo = Vec::<u8>::lift(h, h[14]);
            let hi = Vec::<u8>::lift(h, h[15]);
            let range = Range {
                lo: Bound::Included(&lo),
                hi: Bound::Excluded(&hi),
                limit: 1,
                reverse: false,
            };
            if let Err(e) = store.visit(range, &mut |_, _| {
                args[2] = 1;
                false
            }) {
                args[1] = crate::records::store_tag(e) as u64 + 1;
            }
        }
        phase = call(h, &[], 21, &args);
    }
    for (key, value) in unpack_writes(h, h[18]) {
        writes.push(match value {
            Some(v) => Operation::Put(key, v),
            None => Operation::Delete(key),
        });
    }
    bounds(h[1], h[2], h[3]);
    checked(h)?;
    Ok(u32::try_from(h[17]).ok())
}
fn open(
    schema: &Descriptor<'_>,
    layout_key: fn(CollectionId) -> Vec<u8>,
    store: &dyn Access,
    allow_local: bool,
    writes: &mut Vec<Operation>,
) -> Result<Option<CollectionId>, DescriptorError> {
    let mut h = Words::new(19);
    let keys = schema
        .collections
        .iter()
        .map(|c| layout_key(c.id))
        .collect::<Vec<_>>()
        .lower(&mut h);
    let phase = call(&mut h, &schema.ca_spec(), 20, &[keys, allow_local as u64]);
    serve(&mut h, phase, store, writes)
}
fn rows(
    c: &Collection<'_>,
    records: &[&[u8]],
    store: &dyn Access,
) -> Result<Vec<Option<Vec<u8>>>, Refusal> {
    let mut h = Words::new(19);
    let mut offsets = vec![records.len() as u64];
    offsets.extend(records.iter().map(|b| blob(&mut h, b)));
    let input = push(&mut h, &offsets);
    let p = call(&mut h, &c.spec(), 14, &[input]);
    let keys = Vec::<Vec<u8>>::lift(&h, p);
    let result = store.read_many(&keys.iter().map(Vec::as_slice).collect::<Vec<_>>());
    let (values, failure) = match result {
        Ok(v) => (v, 0),
        Err(e) => (Vec::new(), crate::records::store_tag(e) as u64 + 1),
    };
    let n = push(&mut h, &[values.len() as u64]);
    let tag = call(&mut h, &[], 15, &[p, n, failure]);
    if tag == u32::MAX as u64 {
        Ok(values)
    } else {
        Err(Refusal::lift(&[tag, 0], 0))
    }
}
struct FieldIndex(Words);
#[cfg(test)]
impl FieldIndex {
    fn len(&self) -> usize {
        self.0[10] as usize
    }
}
fn field_puts(batch: &Batch, prefix: &[u8]) -> FieldIndex {
    let mut h = Words::new(19);
    let mut offsets = vec![0];
    for (key, value) in batch.entries() {
        let pair = [blob(&mut h, key), value.map_or(0, |v| blob(&mut h, v))];
        offsets.push(push(&mut h, &pair));
    }
    offsets[0] = (offsets.len() - 1) as u64;
    let entries = push(&mut h, &offsets);
    let b = blob(&mut h, prefix);
    call(&mut h, &[], 7, &[entries, b]);
    FieldIndex(h)
}
fn puts<'b>(c: &Collection<'_>, prefix: &[u8; 6], batch: &'b Batch) -> Box<Puts<'b>> {
    let spec = c.spec();
    let data = std::cell::RefCell::new(field_puts(batch, prefix).0);
    Box::new(move |record| {
        let mut h = data.borrow_mut();
        let top = h.len();
        let r = blob(&mut h, record);
        let p = call(&mut h, &spec, 8, &[r]) as usize;
        let result = h[p + 1..p + 1 + h[p] as usize]
            .iter()
            .map(|&v| (v != 0).then(|| Vec::lift(&h, v)))
            .collect();
        h.resize(top, 0);
        result
    })
}
fn keys(c: &Collection<'_>, record: &[u8], out: &mut Vec<Vec<u8>>) {
    let mut h = Words::new(19);
    let b = blob(&mut h, record);
    let p = call(&mut h, &c.spec(), 9, &[b]);
    out.extend(Vec::<Vec<u8>>::lift(&h, p));
}
fn stored(c: &Collection<'_>, key: &[u8], body: &Row, old: &[Summary]) -> Result<Stored, Invalid> {
    let mut h = Words::new(19);
    let args = [blob(&mut h, key), body.lower(&mut h), list(&mut h, old)];
    let p = call(&mut h, &c.spec(), 10, &args) as usize;
    crate::status(h[1] as u32)?;
    let writes = unpack_writes(&h, h[p + 2]).collect();
    Ok(Stored {
        body: Row::lift(&h, h[p]),
        summaries: Vec::lift(&h, h[p + 1]),
        writes,
    })
}
fn position(c: &Collection<'_>, row: &Row, sums: &[Summary]) -> Result<Position, Invalid> {
    let mut h = Words::new(19);
    let args = [row.lower(&mut h), list(&mut h, sums)];
    let v = call(&mut h, &c.spec(), 11, &args);
    crate::status(h[1] as u32)?;
    Ok(Position::lift(&h, v))
}
fn fill_row(
    c: &Collection<'_>,
    record: Option<(&mut Row, &[Summary])>,
    values: &mut Values,
) -> bool {
    let mut h = Words::new(19);
    let (body, sums) = record
        .as_ref()
        .map_or((0, &[][..]), |(r, s)| (r.lower(&mut h), *s));
    let args = [
        body,
        list(&mut h, sums),
        optional(
            &mut h,
            &values.as_slice()[..values.len().min(c.fields.len())],
        ),
    ];
    let ok = call(&mut h, &c.spec(), 12, &args);
    for _ in 0..h[5] {
        values.next();
    }
    if let Some((r, _)) = record {
        *r = Row::lift(&h, body);
    }
    bounds(h[1], h[2], h[3]);
    ok != 0
}
fn complete(
    c: &Collection<'_>,
    body: &mut Row,
    summaries: &[Summary],
    puts: &[Option<Vec<u8>>],
    held: Option<(&Row, &[Summary])>,
) -> Option<bool> {
    let mut h = Words::new(19);
    let (old, sums) = held.map_or((0, &[][..]), |(r, s)| (r.lower(&mut h), s));
    let args = [
        body.lower(&mut h),
        list(&mut h, summaries),
        optional(&mut h, puts),
        old,
        list(&mut h, sums),
    ];
    let answer = call(&mut h, &c.spec(), 13, &args);
    *body = Row::lift(&h, args[0]);
    bounds(h[1], h[2], h[3]);
    [Some(false), Some(true), None][answer as usize]
}
fn same(old: &Row, held: &[Summary], row: &Row, sums: &[Summary]) -> bool {
    let mut h = Words::new(19);
    let args = [
        old.lower(&mut h),
        list(&mut h, held),
        row.lower(&mut h),
        list(&mut h, sums),
    ];
    call(&mut h, &[], 5, &args) != 0
}
fn fill(scalar: Scalar, sum: &Summary, bytes: Vec<u8>) -> Option<Value> {
    let mut h = Words::new(19);
    let args = [scalar as u64 + 1, sum.lower(&mut h), bytes.lower(&mut h)];
    let v = call(&mut h, &[], 6, &args);
    (v != 0).then(|| Value::lift(&h, v))
}
#[cfg(test)]
#[path = "../tests/support/apart_index.rs"]
mod tests;
