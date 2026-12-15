impl LookPart {
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let r = k::gc_look_part_decode(bytes).unwrap();
        let at = r.at as usize;
        match r.code {
            0 => data::decode(bytes).map(Self),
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
        k::gc_look_part_digest(&data::encode(&self.0)).unwrap()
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
