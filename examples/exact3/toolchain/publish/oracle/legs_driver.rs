struct LegInput<'a> {
    record: &'a Hourly,
    counts: [u64; 6],
    commands: Vec<u8>,
    data: Vec<u8>,
    ranges: Vec<u32>,
    legs: Vec<(&'a str, &'a str)>,
}

impl<'a> LegInput<'a> {
    fn new(record: &'a Hourly) -> Self {
        let counts = [
            record.not_started.len() as u64,
            record.failed_count as u64,
            record.skipped_count as u64,
            record.awaited_count as u64,
            record.refused_count as u64,
            record.passed_count as u64,
        ];
        let mut commands = Vec::new();
        let mut data = Vec::new();
        let mut ranges = Vec::new();
        let mut legs = Vec::new();
        for row in &record.commands {
            let valid = crate::xtc::xtc_qualify_command(
                row.command.as_bytes(),
                row.status.as_bytes(),
                row.execution == ExecutionKind::Artifacts,
                row.exit_code.is_some(),
                row.exit_code == Some(0),
                row.artifact_sha256.is_some(),
                row.artifact_sha256.as_deref().unwrap_or("").as_bytes(),
            )
            .unwrap();
            commands.push(u8::from(valid));
            let start = u32::try_from(data.len()).unwrap();
            data.extend_from_slice(row.capability_scope.as_bytes());
            let end = u32::try_from(data.len()).unwrap();
            for unit in &row.units {
                let offset = u32::try_from(data.len()).unwrap();
                data.extend_from_slice(unit.as_bytes());
                ranges.extend([offset, u32::try_from(data.len()).unwrap(), start, end]);
                legs.push((unit.as_str(), row.capability_scope.as_str()));
            }
        }
        Self {
            record,
            counts,
            commands,
            data,
            ranges,
            legs,
        }
    }

    fn order(&self) -> Option<Vec<u32>> {
        let mut order = vec![u32::MAX; self.legs.len()];
        crate::xtc::xtc_qualify_legs(
            self.record.passed,
            self.record.status.as_bytes(),
            &self.counts,
            &self.commands,
            &self.data,
            &self.ranges,
            &mut order,
        )
        .unwrap()
        .then_some(order)
    }

    fn collect(&self) -> Option<BTreeSet<RequiredLeg>> {
        Some(
            self.order()?
                .into_iter()
                .map(|i| {
                    let (unit, scope) = self.legs[i as usize];
                    RequiredLeg {
                        unit: unit.into(),
                        host_os: self.record.host_os.clone(),
                        host_arch: self.record.host_arch.clone(),
                        capability_scope: scope.into(),
                    }
                })
                .collect(),
        )
    }
}
