        let mut bases = Vec::with_capacity(2 * schema.resource_bases.len());
        for (list, base) in &schema.resource_bases {
            bases.extend([list.0, u64::from(*base)]);
        }
