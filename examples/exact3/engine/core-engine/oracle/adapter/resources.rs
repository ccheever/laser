    fn ce_has_kept(&self, opened: bool, account: Option<&str>, image: bool) -> bool {
        let mut step = 0;
        let mut count = 0;
        let mut keep = false;
        let mut transient = false;
        let mut each = 0;
        let mut source = None;
        let mut fetch = false;
        loop {
            step = ce_bindings::ce_kept_scan(
                step, opened, DATA, account.is_some(), account.is_some_and(|s| !s.is_empty()),
                image, count, keep, transient, fetch, each,
            ).unwrap();
            match step {
                0 => return false,
                1 => return true,
                2 => count = self.plan.resources.len().try_into().unwrap(),
                3 => panic!("invalid kept resource cursor"),
                token if token & 1 == 0 => {
                    let row = self.plan.resources.get(((token - 4) / 2) as usize).unwrap();
                    (keep, transient, each) = (row.keep, row.transient, row.each.len);
                    source = Some(row.source);
                }
                _ => fetch = self.plan.fetch_named(self.plan.str(source.unwrap())).is_some(),
            }
        }
    }
