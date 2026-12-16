        let mut cursor = engine_k::TeMeasure {
            start: self.start as u32, settled: self.settled as u32, next_tab: self.next_tab as u32,
            x_bits: self.x.to_bits(), origin_bits: self.origin.to_bits(),
        };
        let mut fit_end = engine_k::te_selection_fit(cursor.start,end as u32,p.trim_end_at(end) as u32).unwrap() as usize;
        if !soft { fit_end=p.before_ending_places(self.start,fit_end); }
        while let Some(&(i,stop)) = p.tabs().get(self.next_tab) {
            let ew=p.edge_width_at(i);
            let paid=budget.remaining!=0;
            let action=engine_k::te_measure_tab(&mut cursor,i as u32,fit_end as u32,paid,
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
