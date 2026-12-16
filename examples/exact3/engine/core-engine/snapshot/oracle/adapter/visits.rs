    fn locate_visit(&self, id: u64, below: bool) -> Option<String> {
        let routes = self.eval.routes.as_deref()?;
        let value = self.eval.slot(self.plan.router?.0 as usize)?;
        let router = routes.router(value)?;
        let mut ids = vec![];
        let mut starts = vec![];
        let mut locations = vec![];
        for tab in &router.tabs {
            for (position, entry) in tab.stack.iter().enumerate() {
                ids.push(entry.id);
                starts.push(u32::from(position == 0));
                locations.push(&entry.url);
            }
        }
        let handle = if below {
            snapshot_abi::snapshot::ce_dev_style_snapshot_location_beneath(&ids, &starts, id)
        } else {
            snapshot_abi::snapshot::ce_dev_style_snapshot_visit_location(&ids, id)
        }.unwrap();
        let at = handle.checked_sub(1)? as usize;
        Some(locations[at].clone())
    }
