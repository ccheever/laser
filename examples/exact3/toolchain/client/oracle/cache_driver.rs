impl CacheUpdate {
    fn xtc_confirm(&self) -> Result<()> {
        let identity = |meta: fs::Metadata| (meta.dev(), meta.ino());
        let held = self
            ._lock
            .as_ref()
            .and_then(|lock| lock.metadata().ok())
            .map(identity);
        let named = fs::metadata(&self.cache).ok().map(identity);
        let (d, i) = held.unwrap_or_default();
        let (dev, ino) = named.unwrap_or_default();
        if !crate::xtc::xtc_client_confirm(held.is_some(), named.is_some(), d, i, dev, ino).unwrap()
        {
            return Err(refuse("toolchain.directory-changed", local::CHANGED));
        }
        Ok(())
    }
    fn xtc_drain(&mut self, commit: bool) {
        let locked = self._lock.is_some();
        let ours = !commit && locked && self.confirm().is_ok();
        let mut state = [
            self.installed.len(),
            self.linked.len(),
            self.created.len(),
            self.restamp.len(),
            0,
        ]
        .map(|n| u32::try_from(n).unwrap());
        let mut index = [0];
        let mut stamps: Vec<_> = self.restamp.drain(..).map(Some).collect();
        loop {
            let op = crate::xtc::xtc_client_step(
                commit,
                self.committed,
                locked,
                ours,
                &mut state,
                &mut index,
            )
            .unwrap();
            let i = index[0] as usize;
            match op {
                0 => break,
                1 => {
                    let _ = fs::remove_dir_all(&self.installed[i]);
                }
                2 => {
                    let _ = fs::remove_file(&self.linked[i]);
                }
                3 => {
                    let _ = fs::remove_dir(&self.created[i]);
                }
                4 => {
                    let (tree, complete) = stamps[i].take().unwrap();
                    let _ = cache::restamp(&tree, complete, true, true);
                }
                _ => unreachable!(),
            }
        }
    }
}
