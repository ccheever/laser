impl<'a, S: Store> ServedPages<'a, S> {
    fn check_authority(&self) -> Result<(), Refusal> {
        match k::col_page_check(!self.engine.uncertain.get(), 0, 0, 0).unwrap() {
            13 => Err(Refusal::LostAuthority),
            _ => Ok(()),
        }
    }
    pub fn read(&self, demand: Demand, limit: usize) -> Result<(u64, Vec<Presented>), Refusal> {
        let code = k::col_page_check(
            !self.engine.uncertain.get(),
            demand.collection,
            self.admitted.collection.id,
            limit as u64,
        )
        .unwrap();
        let result = match code {
            8 => return Err(Refusal::WrongCollection),
            13 => return Err(Refusal::LostAuthority),
            1 => false,
            2 => true,
            _ => unreachable!(),
        };
        let head = self.resume()?.0;
        let rows = if result {
            let view = self.engine.read_at_head(&demand, head)?;
            let rows = view.rows();
            let take = k::col_page_count(limit as u64, rows.len() as u64).unwrap();
            rows.take(take as usize).cloned().collect()
        } else {
            vec![]
        };
        Ok((head, rows))
    }
    pub fn maintain(&mut self) -> Result<bool, Refusal> {
        let owed = self.engine.maintain()?;
        if !k::col_page_publish(&mut self.reclaim, false, false).unwrap() {
            return Ok(owed);
        }
        Ok(self.reclaim(MAX_BATCH_BYTES)? || owed)
    }
    pub fn reclaim(&mut self, limit: usize) -> Result<bool, Refusal> {
        let (_, saved) = self.resume()?;
        let live = saved.map_or([0; 2], |c| [c.active(), c.target()]);
        let slice = space::slice(
            self.store(),
            self.admitted.collection.id,
            live,
            limit,
            self.reclaim[1] != 0,
        );
        let batch = self.engine.fence(slice)?;
        let part = batch.as_ref().and_then(|b| b.1.as_ref());
        let mut phase =
            k::col_page_reclaim(&mut self.reclaim, 0, 0, batch.is_some(), part.is_some()).unwrap();
        let mut status = Ok(());
        loop {
            let requested = match phase {
                1 => &batch.as_ref().unwrap().0,
                2 => part.unwrap(),
                3 => return Ok(true),
                4 => return Ok(false),
                5 => return Err(status.unwrap_err()),
                _ => unreachable!(),
            };
            status = self.engine.commit(requested, Durability::Strict);
            let reply = match status {
                Ok(()) => 0,
                Err(Refusal::Full) => 1,
                Err(_) => 2,
            };
            phase =
                k::col_page_reclaim(&mut self.reclaim, phase, reply, true, part.is_some()).unwrap();
        }
    }
}
impl<S: Store> ServedPage<'_, '_, S> {
    pub fn commit(self, token: Option<String>, limit: usize) -> Result<(), Refusal> {
        self.owner.check_authority()?;
        let mut seq = [0];
        let stage = self.staged.as_ref();
        match k::col_page_commit(
            stage.is_some(),
            stage.is_some_and(|s| s.next.next),
            token.is_some(),
            stage.is_some_and(|s| s.writes.is_some()),
            self.head,
            &mut seq,
        )
        .unwrap()
        {
            1 => return Err(Refusal::WrongPage),
            2 => return Ok(()),
            3 => return Err(Refusal::Exhausted),
            4 => (),
            _ => unreachable!(),
        }
        let staged = self.staged.unwrap();
        let mut writes = staged.writes.unwrap();
        let p = self.owner.admitted;
        let fields: Vec<_> = apart_fields(p.collection).collect();
        let saved = staged.next.write();
        let mut layout = vec![0; fields.len() + saved.len() + 4];
        assert!(k::col_page_layout(&fields, p.source, &saved, &mut layout).unwrap());
        let mut keys = [0; 49];
        assert!(k::col_page_keys(p.collection.id, p.source, &mut keys).unwrap());
        writes.put(keys[..10].to_vec(), p.encode_head(seq[0])?)?;
        writes.put(
            keys[10..21].to_vec(),
            token.unwrap_or_default().into_bytes(),
        )?;
        writes.put(keys[21..28].to_vec(), layout)?;
        writes.limit_submitted(limit)?;
        let status = self.owner.engine.commit_marks(
            &writes.finish(false)?,
            Durability::Strict,
            staged.marks.into_jobs(),
            Default::default(),
        );
        k::col_page_publish(&mut self.owner.reclaim, staged.retires, status.is_ok()).unwrap();
        status
    }
}
