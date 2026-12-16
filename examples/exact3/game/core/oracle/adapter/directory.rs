        // Convert the schema to two K slices in a single temporary loan.
        // Small registrations need no heap space. Larger ones spill once.
        let n = schema.content.len() + schema.registration.paged.len();
        let mut inline = [0_u64; 32];
        let mut spill;
        let words = if n <= inline.len() {
            &mut inline[..n]
        } else {
            spill = vec![0_u64; n];
            &mut spill[..]
        };
        let (content, paged) = words.split_at_mut(schema.content.len());
        for (dst, &slot) in content.iter_mut().zip(&schema.content) {
            *dst = slot as u64;
        }
        for (dst, row) in paged.iter_mut().zip(&schema.registration.paged) {
            *dst = row.0;
        }
        let slots: Vec<Slot> = schema.resources.iter().enumerate().map(|(i, entry)| {
            let binding = crate::gc::gc_resource_binding(i as u64, entry.id, content, paged).unwrap();
            Slot {
                content: binding.sealed,
                paged_hash: schema.registration.paged.get(binding.callback as usize).map(|row| row.1),
                name: entry.name,
                ..Slot::default()
            }
        }).collect();
