        let directory = schema.stage_directory.get_or_init(|| {
            let mut session = crate::column_owner::host::Session::new(1).unwrap();
            session.create(0).unwrap();
            for &i in &schema.saved {
                let column = schema.columns[i];
                let game = column.writer == crate::registry::By::Game;
                assert!(session.add(0, column.id, u32::try_from(i).unwrap(), game).unwrap());
            }
            std::cell::RefCell::new(session)
        });
        let selected = directory.borrow_mut().find(0, id).unwrap();
        if selected == u32::MAX {
            return Err(Unstaged::Column(id));
        }
        self.check_ordinal(k, true);
        let slot = selected as usize;
