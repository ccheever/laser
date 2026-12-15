        (0..self.registration.lists.len()).map(|i| {
            let plan = crate::gc::gc_schema_kinds(
                &self.wire.words, self.registration.page_rows.try_into().unwrap(),
                i.try_into().unwrap(),
            ).unwrap();
            let start = plan.first as usize;
            let kinds = self.columns[start..start + plan.count as usize].iter()
                .map(|column| (column.kind)(plan.rows as usize)).collect();
            (ListId(plan.id), kinds)
        }).collect()
