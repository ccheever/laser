        use crate::WorkTarget;
        let (kind, index, mutation) = match target {
            WorkTarget::Resource(i) => (0, i, 0),
            WorkTarget::Member { family, .. } => (1, family, 0),
            WorkTarget::Mutation { source, .. } => (2, usize::MAX, source.0),
        };
        let records = &self.plan.resources;
        let row = ffi::cp_session_data_source(kind, u32::try_from(index).unwrap_or(u32::MAX),
            records.len().try_into().unwrap(), records.get(index).map_or(0, |r| r.source.0),
            mutation).unwrap();
        assert_ne!(row, u64::MAX);
        let resource = (row >> 32) as u32;
        (self.plan.str(exact_plan::StrId(row as u32)),
            (resource != u32::MAX).then_some(resource as usize))
