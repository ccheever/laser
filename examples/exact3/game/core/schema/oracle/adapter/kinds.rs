        (0..self.registration.lists.len()).map(|i| {
            let plan = crate::gc::gc_schema_kinds(
                &self.wire.words, self.registration.page_rows.try_into().unwrap(),
                i.try_into().unwrap(),
            ).unwrap();
            let start = plan.first as usize;
            let mut kinds: Vec<_> = self.columns[start..start + plan.count as usize].iter()
                .map(|column| (column.kind)(plan.rows as usize)).collect();
            let specs: Vec<_> = kinds.iter().flat_map(Kind::schema_spec).collect();
            let mut layout = vec![0; kinds.len()*5];
            let n = crate::gc::gc_schema_columns(
                &specs, plan.rows, isize::MAX as u64, &mut layout,
            ).unwrap();
            assert!(n <= plan.count, "invalid registered column directory");
            kinds.truncate(n as usize);
            for (slot, (kind, words)) in kinds.iter_mut().zip(layout.chunks_exact(5)).enumerate() {
                kind.schema_install(words, slot);
            }
            (ListId(plan.id), kinds)
        }).collect()
