pub fn validate_permanent_field_numbers(c: &Collection<'_>) -> Result<(), DescriptorError> {
    shape_digest_by_field_number(c).map(drop)
}
pub fn shape_digest_by_field_number(c: &Collection<'_>) -> Result<u64, DescriptorError> {
    let data: Vec<_> = c
        .fields
        .iter()
        .flat_map(|f| {
            [
                f.number,
                f.scalar as u32 + 1,
                f.nullable as u32,
                f.apart.is_some() as u32,
            ]
        })
        .collect();
    let mut h = vec![0; data.len() * 2 + 16];
    let digest = ca_boundary::ffi::ca_digest_fields(c.id, &data, &mut h).unwrap();
    match h[1] {
        0 => Ok(digest),
        103 => Err(DescriptorError::DuplicateField(h[2] as u32, h[3] as u32)),
        _ => unreachable!(),
    }
}

impl FormatRange {
    pub fn is_valid(self) -> bool {
        ca_boundary::ffi::ca_format_query(self.min_reader_version, self.written_version, 0, false)
            .unwrap()
    }
    pub fn reads(self, version: u32) -> bool {
        ca_boundary::ffi::ca_format_query(
            self.min_reader_version,
            self.written_version,
            version,
            true,
        )
        .unwrap()
    }
    pub fn check_rollback_compatible(previous: Self, next: Self) -> Result<(), EvolutionError> {
        match ca_boundary::ffi::ca_rollback(
            previous.min_reader_version,
            previous.written_version,
            next.min_reader_version,
            next.written_version,
        )
        .unwrap()
        {
            0 => Ok(()),
            1 => Err(EvolutionError::InvalidRange),
            2 => Err(EvolutionError::RequiresStagedRecovery {
                previous_max_reader: previous.written_version,
                next_written: next.written_version,
            }),
            _ => unreachable!(),
        }
    }
}

impl DurabilityClass {
    fn query(self, sole: bool) -> bool {
        let (local, id) = match self {
            Self::SoleCopyLocal => (true, 0),
            Self::Synced { source } => (false, source),
        };
        ca_boundary::ffi::ca_durability(local, id, sole).unwrap()
    }
    pub fn is_sole_copy(self) -> bool {
        self.query(true)
    }
    pub fn is_sourced(self) -> bool {
        self.query(false)
    }
}
