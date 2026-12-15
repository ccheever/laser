        let content: Vec<u64> = schema.content.iter().map(|&s| s as u64).collect();
        let paged: Vec<u64> = schema.registration.paged.iter().map(|row| row.0).collect();
        let slots = schema.resources.iter().enumerate().map(|(i, entry)| {
            let binding = crate::gc::gc_resource_binding(i as u64, entry.id, &content, &paged).unwrap();
            Slot {
                content: binding.sealed,
                paged_hash: schema.registration.paged.get(binding.callback as usize).map(|row| row.1),
                name: entry.name,
                ..Slot::default()
            }
        }).collect();
        let mut bases = Vec::with_capacity(2 * schema.resource_bases.len());
        for (list, base) in &schema.resource_bases {
            bases.extend([list.0, u64::from(*base)]);
        }
