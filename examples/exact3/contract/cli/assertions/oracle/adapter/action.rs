        let write_ids: Vec<u32> = allowed_writes.iter().map(|s|s.0).collect();
        let n=self.plan.slots.len();
        let mut state=vec![0;2+n*2];
        if !cli_k::cli_scenario_begin(n.try_into().unwrap(),&write_ids,&mut state).unwrap() {
            return Err("invalid slot table".into());
        }
        let res = {
            let mut scope = PureScope {
                slots: &mut self.slots,
                transaction: Some(&mut state),
                derives: &self.derives,
                cached_derives: &self.cached_derives,
                params: &params,
            };
            run(&steps, &self.plan, &mut scope)
        };
        let phase=cli_k::cli_scenario_resume(res.is_ok(),&mut state).unwrap();
        if phase==3 { return Err(format!("{:?}",res.unwrap_err())); }
        assert_eq!(phase,1);
        let next=self.slots.snapshot(&state);
        for &sid in &allowed_writes {
            let slot=&self.plan.slots[sid.0 as usize];
            if !next.get(sid.0).unwrap().conforms(&self.plan,slot.ty) {
                assert_eq!(cli_k::cli_scenario_resume(false,&mut state).unwrap(),3);
                return Err(format!("slot `{}` write does not conform to its declared type",self.plan.str(slot.name)));
            }
        }
        let saved=std::mem::replace(&mut self.slots,next);
        let result=self.recompute_derives();
        if cli_k::cli_scenario_resume(result.is_ok(),&mut state).unwrap()==3 {
            self.slots=saved;
            let _=self.recompute_derives();
        }
        result
