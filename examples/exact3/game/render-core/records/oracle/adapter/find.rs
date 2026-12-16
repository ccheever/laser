    pub(crate) fn find(&self, key: &Key) -> Option<u32> {
        let Some(entity) = self.chained(key) else {
            let pos = self.keys.seek(&self.rows,key);
            return (pos.code==2).then_some(pos.slot);
        };
        let Owner::Entity(e) = &key.1 else { unreachable!() };
        let answer = k::rc_store_find(
            &self.by_entity.heads, &self.by_entity.links, entity, e.generation, key.2,
        ).unwrap();
        #[cfg(debug_assertions)]
        self.steps.set(self.steps.get() + (answer >> 32));
        (answer as u32 != NONE).then_some(answer as u32)
    }

    fn link(rows: &[Option<Row>], keys: &mut Directory, by: &mut EntityIndex, key: &Key, at: Index) {
        if let (Some(entity), Owner::Entity(e)) = (at.0, &key.1) {
            by.link(entity, e.generation, key.2, at.1);
        } else {
            keys.insert(rows,key, at.1);
        }
    }

    fn unlink(&mut self, key: &Key) -> Option<u32> {
        let Some(entity) = self.chained(key) else {
            return self.keys.remove(&self.rows,key);
        };
        let index = self.find(key)?;
        let Owner::Entity(e) = &key.1 else { unreachable!() };
        assert!(k::rc_store_unlink(
            &mut self.by_entity.heads, &mut self.by_entity.links, entity, e.generation, key.2, index,
        ).unwrap());
        Some(index)
    }
