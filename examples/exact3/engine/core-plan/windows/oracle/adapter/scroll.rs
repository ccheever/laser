        let mut rows = self.mounted.iter().filter_map(|m| match m.child {
            Child::Row(i) => Some(i),
            Child::Space(..) => None,
        });
        let first = rows.next();
        let stop = rows.next_back().or(first).map_or(0, |i| i+1);
        let first = first.unwrap_or(0);
        let total = index.total_height();
        let mut leads = self.lead_mult.map(f64::to_bits);
        let (mut supplied, mut top, mut bottom) = (0, 0., 0.);
        loop {
            let reply = abi::cp_windows_scroll(
                self.offset, height, total, step, self.options.estimate,
                old.lead_mult[0], old.lead_mult[1], first.try_into().unwrap(),
                stop.try_into().unwrap(), index.len().try_into().unwrap(), supplied,
                top, bottom, &mut leads
            ).unwrap();
            match reply {
                0 => break,
                1 if supplied & 1 == 0 => {
                    top = index.prefix(first).unwrap();
                    supplied |= 1;
                }
                2 if supplied & 2 == 0 => {
                    bottom = index.prefix(stop).unwrap();
                    supplied |= 2;
                }
                _ => panic!("invalid window prefix request"),
            }
        }
        self.lead_mult = leads.map(f64::from_bits);
