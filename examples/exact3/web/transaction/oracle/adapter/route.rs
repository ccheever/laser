        let arms_id=intern_tx(&mut self.arms,&arms.cloned());
        let id=transaction_k::web_transaction_route_get(&mut self.rows,&mut self.state,tx_split,arms_id,0).unwrap();
        if id!=0{return self.facts[id as usize-1].clone()}
        let facts=compute();
        let candidate=u32::try_from(self.facts.len()+1).unwrap();
        self.rows.resize(candidate as usize*3,0);
        let id=transaction_k::web_transaction_route_get(&mut self.rows,&mut self.state,tx_split,arms_id,candidate).unwrap();
        assert_eq!(id,i64::from(candidate));
        self.facts.push(facts.clone());
        facts
