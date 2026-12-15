// ABI conversions only. The immutable input backing every borrow is
// the same loan passed through K validation.
fn wire_status(code: u32) -> Result<(), CoreFault> {
    match code {
        0 => Ok(()),
        11 => Err(CoreFault::AllocationRefused),
        14 => Err(MalformedRecord),
        _ => panic!("unknown codec status {code}"),
    }
}

fn with_schema<T>(
    desc: &TypeDesc,
    f: impl FnOnce(&[u32]) -> Result<T, CoreFault>,
) -> Result<T, CoreFault> {
    let count = 2 + 4 * desc.fields.len();
    let mut local = [0; 66];
    let mut spill = Vec::new();
    let words = if count <= local.len() {
        &mut local[..count]
    } else {
        spill.try_reserve_exact(count)?;
        spill.resize(count, 0);
        &mut spill[..]
    };
    words[0] = desc.tag.into();
    words[1] = desc.version.into();
    for (out, field) in words[2..].chunks_exact_mut(4).zip(desc.fields) {
        out.copy_from_slice(&[
            field.id.into(),
            field.wire_kind as u32,
            field.offset.into(),
            field.max_len,
        ]);
    }
    f(words)
}

fn from_words<'a>(words: &[u64], bytes: &'a [u8]) -> FieldValue<'a> {
    let part = || &bytes[words[2] as usize..][..words[3] as usize];
    match words[0] {
        1 => FieldValue::Bool(words[1] != 0),
        2 => FieldValue::U32(words[1] as u32),
        3 => FieldValue::I64(words[1] as i64),
        4 => FieldValue::Bytes(part()),
        5 => FieldValue::Utf8(core::str::from_utf8(part()).expect("validated K field")),
        6 => FieldValue::Null,
        tag => panic!("unknown K field {tag}"),
    }
}

#[derive(Default)]
pub struct BinaryCodec {
    #[cfg(debug_assertions)]
    fields_decoded: u64,
}

impl BinaryCodec {
    pub fn fields_decoded(&self) -> u64 {
        #[cfg(debug_assertions)]
        let n = self.fields_decoded;
        #[cfg(not(debug_assertions))]
        let n = 0;
        core_k::core_wire_count(n, cfg!(debug_assertions)).unwrap()
    }

    pub fn encode(&self, desc: &TypeDesc, values: &[FieldValue<'_>]) -> Result<Vec<u8>, CoreFault> {
        let mut words = Vec::new();
        words.try_reserve_exact(values.len() * 4)?;
        let mut payload = Vec::new();
        for v in values {
            let (kind, bits, bytes): (WireKind, u64, &[u8]) = match *v {
                FieldValue::Bool(x) => (WireKind::Bool, x.into(), &[]),
                FieldValue::U32(x) => (WireKind::U32, x.into(), &[]),
                FieldValue::I64(x) => (WireKind::I64, x as u64, &[]),
                FieldValue::Bytes(b) => (WireKind::Bytes, 0, b),
                FieldValue::Utf8(s) => (WireKind::Utf8, 0, s.as_bytes()),
                FieldValue::Null => (WireKind::Null, 0, &[]),
            };
            words.extend([kind as u64, bits, payload.len() as u64, bytes.len() as u64]);
            payload.try_reserve(bytes.len())?;
            payload.extend_from_slice(bytes);
        }
        with_schema(desc, |schema| {
            let query = core_k::core_wire_encode(schema, &words, &payload, &mut []).unwrap();
            let size = (query >> 32) as usize;
            if size == 0 {
                wire_status(query as u32)?;
            }
            let mut out = Vec::new();
            out.try_reserve_exact(size)?;
            out.resize(size, 0);
            let result = core_k::core_wire_encode(schema, &words, &payload, &mut out).unwrap();
            wire_status(result as u32)?;
            assert_eq!(size, (result >> 32) as usize);
            Ok(out)
        })
    }

    pub fn validate<'a>(desc: &TypeDesc, bytes: &'a [u8]) -> Result<RecordView<'a>, CoreFault> {
        with_schema(desc, |schema| {
            let view = core_k::core_wire_validate(schema, bytes).unwrap();
            wire_status(view as u32)?;
            Ok(RecordView {
                bytes,
                start: (view >> 32) as u32,
                count: desc.fields.len() as u32,
            })
        })
    }

    pub fn decode<'a>(
        &mut self,
        desc: &TypeDesc,
        bytes: &'a [u8],
    ) -> Result<Vec<FieldValue<'a>>, CoreFault> {
        let n = desc.fields.len();
        let mut words = Vec::new();
        words.try_reserve_exact(1 + 4 * n)?;
        words.resize(1 + 4 * n, 0);
        with_schema(desc, |schema| {
            wire_status(
                core_k::core_wire_decode(
                    schema,
                    bytes,
                    self.fields_decoded(),
                    cfg!(debug_assertions),
                    &mut words,
                )
                .unwrap(),
            )
        })?;
        let mut values = Vec::new();
        values.try_reserve_exact(n)?;
        values.extend(words[1..].chunks_exact(4).map(|w| from_words(w, bytes)));
        #[cfg(debug_assertions)]
        {
            self.fields_decoded = words[0];
        }
        Ok(values)
    }
}

pub struct RecordView<'a> {
    bytes: &'a [u8],
    start: u32,
    count: u32,
}
impl<'a> RecordView<'a> {
    pub fn fields(&self) -> impl Iterator<Item = FieldValue<'a>> + '_ {
        (0..self.count).map(|i| {
            let mut words = [0; 4];
            let result =
                core_k::core_wire_field(self.bytes, self.start, self.count, i, &mut words).unwrap();
            wire_status(result).expect("validated K view");
            from_words(&words, self.bytes)
        })
    }
}
