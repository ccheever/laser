        let mut key=tx_arms(arms);
        key.push(u8::from(tx_split));
        let (id,_)=self.storage.call(&key,&[],&[],0);
        if id!=0{return self.facts[id-1].clone()}
        let facts=compute();
        let candidate=u32::try_from(self.facts.len()+1).unwrap();
        let (id,_)=self.storage.call(&key,&[],&[],candidate);
        assert_eq!(id,candidate as usize);
        self.facts.push(facts.clone());
        facts
