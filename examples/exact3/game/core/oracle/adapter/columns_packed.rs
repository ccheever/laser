        let saved = schema.stage_directory.get_or_init(|| {
            let mut words = Vec::with_capacity(3 * schema.saved.len());
            for &i in &schema.saved {
                let column = schema.columns[i];
                words.extend([
                    column.id,
                    i as u64,
                    u64::from(column.writer == crate::registry::By::Game),
                ]);
            }
            words
        });
        let selected = crate::gc::gc_staging_column(saved, id).unwrap();
        if selected == u32::MAX {
            return Err(Unstaged::Column(id));
        }
        self.check_ordinal(k, true);
        let slot = selected as usize;
