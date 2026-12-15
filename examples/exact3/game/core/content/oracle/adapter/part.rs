impl LookPart {
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let mut entries = vec![0; bytes.len().saturating_sub(20) / 24 * 4];
        let r = k::gc_content_part_unpack(bytes, &mut entries).unwrap();
        let at = r.at as usize;
        match r.code {
            0 => {
                let view = |span: u64| &bytes[span as u32 as usize..][..(span >> 32) as usize];
                let rows = entries
                    .chunks_exact(4)
                    .take(r.count as usize)
                    .map(|row| LookBytes {
                        row: row[0],
                        key: row[1],
                        bytes: view(row[2]).into(),
                        spelling: std::str::from_utf8(view(row[3])).unwrap().into(),
                    })
                    .collect();
                Ok(Self(Part {
                    description: r.description,
                    checksum: r.checksum,
                    rows,
                }))
            }
            2 => Err(DecodeError::End { at }),
            _ => Err(DecodeError::Invalid {
                at,
                what: match r.code {
                    3 => "a count within the bytes",
                    4 => "a length within the bytes",
                    5 => "UTF-8",
                    _ => "the end of the value",
                },
            }),
        }
    }
    pub fn digest(&self) -> u64 {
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
        k::gc_look_part_digest(&bytes).unwrap()
    }
    pub fn read<A: Authored>(&self, description: u64) -> Result<LookRows, Fragment> {
        match k::gc_content_part_header(
            self.0.description,
            description,
            self.0.checksum,
            self.digest(),
        )
        .unwrap()
        {
            752 => return Err(no::description(self.0.description, description)),
            753 => return Err(no::look_part(0, 0)),
            _ => {}
        }
        let readers = Readers::checked::<A>()?;
        let ids = readers.0.iter().map(|r| r.0).collect::<Vec<_>>();
        let mut rows = LookRows::default();
        let mut last = (0, 0);
        for (i, row) in self.0.rows.iter().enumerate() {
            let at = k::gc_content_reader(
                &ids,
                row.row,
                row.key,
                last.0,
                last.1,
                row.spelling.as_bytes(),
                i == 0,
            )
            .unwrap();
            let refused = || no::look_part(row.row, row.key);
            let decoder = readers.0.get(at as usize).ok_or_else(refused)?.1;
            let value = decoder(&rows, &row.bytes).map_err(|_| refused())?;
            rows.install(row.row, &row.spelling, &row.bytes, value);
            last = (row.row, row.key);
        }
        Ok(rows)
    }
}
