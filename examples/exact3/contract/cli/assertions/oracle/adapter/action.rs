        let write_ids: Vec<u32> = allowed_writes.iter().map(|s|s.0).collect();
        let n=self.slots.len();
        let mut state=vec![0;2+n*2];
        if !cli_k::cli_scenario_begin(n.try_into().unwrap(),&write_ids,&mut state).unwrap() {
            return Err("invalid slot table".into());
        }
        let mut values=self.slots.clone();
        values.resize(2*n,Value::Unit);
        let res = {
            let mut scope = PureScope {
                read_slots: &[],
                transaction: Some((&mut state, &mut values)),
                derives: &self.derives,
                cached_derives: &mut self.cached_derives,
                params: &params,
            };
            run(&steps, &self.plan, &mut scope)
        };
        let phase=cli_k::cli_scenario_resume(res.is_ok(),&mut state).unwrap();
        if phase==3 { return Err(format!("{:?}",res.unwrap_err())); }
        assert_eq!(phase,1);
        let read = |state:&[u32]| -> Vec<Value> {
            (0..n).map(|i|values[cli_k::cli_scenario_read(i as u32,state).unwrap() as usize].clone()).collect()
        };
        let next=read(&state);
        for &sid in &allowed_writes {
            let slot=&self.plan.slots[sid.0 as usize];
            if !next[sid.0 as usize].conforms(&self.plan,slot.ty) {
                assert_eq!(cli_k::cli_scenario_resume(false,&mut state).unwrap(),3);
                return Err(format!("slot `{}` write does not conform to its declared type",self.plan.str(slot.name)));
            }
        }
        self.slots=next;
        let result=self.recompute_derives();
        if cli_k::cli_scenario_resume(result.is_ok(),&mut state).unwrap()==3 {
            self.slots=read(&state);
            let _=self.recompute_derives();
        }
        result
