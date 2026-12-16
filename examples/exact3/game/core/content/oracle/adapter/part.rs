#[derive(Clone)]
struct Transport {
    header: k::GcLookPart,
    entries: Vec<u64>,
    bytes: Vec<u8>,
}
impl Transport {
    fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut entries = vec![0; bytes.len().saturating_sub(20) / 24 * 4];
        let header = k::gc_content_part_unpack(bytes, &mut entries).unwrap();
        let at = header.at as usize;
        match header.code {
            0 => {
                entries.truncate(header.count as usize * 4);
                Ok(Self {
                    header,
                    entries,
                    bytes: bytes.to_vec(),
                })
            }
            2 => Err(DecodeError::End { at }),
            _ => Err(DecodeError::Invalid {
                at,
                what: match header.code {
                    3 => "a count within the bytes",
                    4 => "a length within the bytes",
                    5 => "UTF-8",
                    _ => "the end of the value",
                },
            }),
        }
    }
}

impl LookPart {
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        Transport::decode(bytes).map(|p| Self(p.into()))
    }
    #[cfg(not(all(test, debug_assertions)))]
    fn wire(&self) -> std::borrow::Cow<'_, Transport> {
        std::borrow::Cow::Borrowed(&self.0)
    }
    pub fn digest(&self) -> u64 {
        k::gc_look_part_digest(&self.wire().bytes).unwrap()
    }
    pub fn read<A: Authored>(&self, description: u64) -> Result<LookRows, Fragment> {
        self.read_with::<A>(description, None)
    }
    pub fn read_style<A: Authored, T: LookRow>(
        &self,
        description: u64,
        bind: fn(u32) -> T,
    ) -> Result<LookRows, Fragment> {
        self.read_with::<A>(description, Some(&|word| Rc::new(bind(word))))
    }
    fn read_with<A: Authored>(
        &self,
        description: u64,
        style: Option<&dyn Fn(u32) -> Rc<dyn Any>>,
    ) -> Result<LookRows, Fragment> {
        let wire = self.wire();
        let mut part = wire.header;
        let bytes = &wire.bytes;
        match k::gc_content_part_header(
            part.description,
            description,
            part.checksum,
            k::gc_look_part_digest(bytes).unwrap(),
        )
        .unwrap()
        {
            752 => return Err(no::description(part.description, description)),
            753 => return Err(no::look_part(0, 0)),
            _ => {}
        }
        let readers = Readers::checked::<A>()?;
        let ids = readers.0.iter().map(|r| r.0).collect::<Vec<_>>();
        let mut rows = LookRows::default();
        loop {
            let r = k::gc_content_part_next(&mut part, &wire.entries, bytes, &ids).unwrap();
            let refused = || no::look_part(part.row, part.key);
            match r.action {
                0 => return Ok(rows),
                1 => {
                    let data = &bytes[r.first as usize..][..r.count as usize];
                    let key = &bytes[r.name as usize..][..r.size as usize];
                    let value = if let Some(bind) = style {
                        rows.charge(0, true);
                        let word =
                            k::gc_content_decode_style(part.row, part.key, false, data).unwrap();
                        bind(word.checked_sub(1).ok_or_else(refused)?.try_into().unwrap())
                    } else {
                        (readers.0[r.reader as usize].1)(&rows, data).map_err(|_| refused())?
                    };
                    rows.install(part.row, std::str::from_utf8(key).unwrap(), data, value);
                }
                _ => return Err(refused()),
            }
        }
    }
}

// The pinned in-module unit test constructs and mutates the private
// Part fields directly. Project that fixture through the same K codec.
#[cfg(all(test, debug_assertions))]
impl From<Transport> for Part {
    fn from(p: Transport) -> Self {
        let r = p.header;
        let bytes = &p.bytes;
        let view = |span: u64| &bytes[span as u32 as usize..][..(span >> 32) as usize];
        let rows = p
            .entries
            .chunks_exact(4)
            .take(r.count as usize)
            .map(|row| LookBytes {
                row: row[0],
                key: row[1],
                bytes: view(row[2]).into(),
                spelling: std::str::from_utf8(view(row[3])).unwrap().into(),
            })
            .collect();
        Part {
            description: r.description,
            checksum: r.checksum,
            rows,
        }
    }
}
#[cfg(all(test, debug_assertions))]
impl LookPart {
    fn wire(&self) -> std::borrow::Cow<'_, Transport> {
        let mut entries = Vec::new();
        let mut pool = Vec::new();
        for r in &self.0.rows {
            let mut append = |b: &[u8]| {
                let span = u32::try_from(pool.len()).unwrap() as u64
                    | (u64::from(u32::try_from(b.len()).unwrap()) << 32);
                pool.extend_from_slice(b);
                span
            };
            entries.extend([
                r.row,
                r.key,
                append(&r.bytes),
                append(r.spelling.as_bytes()),
            ]);
        }
        let mut bytes = vec![0; 20 + 24 * self.0.rows.len() + pool.len()];
        let n = k::gc_content_part_pack(
            self.0.description,
            self.0.checksum,
            &entries,
            &pool,
            &mut bytes,
        )
        .unwrap();
        assert_eq!(n as usize, bytes.len());

        std::borrow::Cow::Owned(Transport::decode(&bytes).unwrap())
    }
}
