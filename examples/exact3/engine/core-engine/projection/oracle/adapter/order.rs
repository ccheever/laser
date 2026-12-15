        let updates=self.items.iter().map(|(i,_)|*i as u32).collect::<Vec<_>>();
        let starts=self.splices.iter().map(|s|s.at as u32).collect::<Vec<_>>();
        let mut runs=Vec::new();
        self.fresh_runs(|(_,run,offset),range| {
            runs.extend([run as u32,offset as u32,range.start as u32,range.end as u32]);
        });
        let mut order=vec![0;updates.len()+self.fresh.len()];
        assert_eq!(ce_bindings::ce_projection_change(&updates,&starts,&self.held,&runs,
            self.fresh.len() as u32,&mut order).unwrap(),0);
        order.into_iter().map(|id| {
            let i=id as usize;
            if i<updates.len(){&self.items[i].1} else {&self.fresh[i-updates.len()].item}
        }).collect()
