        let mut cursor = engine_k::TeMeasure {
            start: selection_index(self.start), settled: selection_index(self.settled), next_tab: selection_index(self.next_tab),
            x_bits: self.x.to_bits(), origin_bits: self.origin.to_bits(),
        };
        let mut fit_end = engine_k::te_selection_fit(cursor.start,selection_index(end),selection_index(p.trim_end_at(end))).unwrap() as usize;
        if !soft { fit_end=p.before_ending_places(self.start,fit_end); }
        while let Some(&(i,stop)) = p.tabs().get(self.next_tab) {
            let ew=p.edge_width_at(i);
            let paid=budget.remaining!=0;
            let action=engine_k::te_measure_tab(&mut cursor,selection_index(i),selection_index(fit_end),paid,
                p.prefix[i],p.prefix[self.settled],ew.0,ew.1,stop.interval,stop.minimum).unwrap();
            match action {
                0 => break,
                1 => return None,
                2 => {
                    assert!(budget.charge(1));
                    self.x=f64::from_bits(cursor.x_bits);
                    self.settled=cursor.settled as usize;
                    self.next_tab=cursor.next_tab as usize;
                }
                4 => {
                    assert!(budget.charge(1));
                    self.x=f64::from_bits(cursor.x_bits);
                    panic!("defined layout length: NanInput");
                }
                _ => unreachable!(),
            }
        }
