    fn catalog_request(&self,op:u8,name:&str) -> Vec<u8> {
        let input=crate::catalog_loan::request(&self.catalog,op,name);
        let mut d=vec![0;7.max(self.plan.resources.len()*4)];
        let n=cli_k::cli_bake_catalog_entry(&input,&mut d).unwrap();
        d.truncate(usize::try_from(n).expect("invalid resource table"));
        d
    }

    fn entry(&self,name:&str) -> Option<(usize,[u8;3])> {
        let d=self.catalog_request(2,name);
        if d.is_empty(){return None;}
        let key=word(&d,0);
        let mut query=words([2,key]);
        query.extend_from_slice(&self.catalog);
        let flags=invoke(cli_k::cli_bake_flags,&query,3);
        Some((key as usize,flags.try_into().unwrap()))
    }

    pub(crate) fn pending(&self) -> Vec<String> {
        self.catalog_request(1,"").chunks_exact(4).map(|row|{
            let i=u32::from_le_bytes(row.try_into().unwrap()) as usize;
            self.plan.str(self.plan.resources[i].name).to_owned()
        }).collect()
    }
    pub(crate) fn resource(&self,name:&str) -> Option<&Value> {
        self.eval.resource_at(self.entry(name)?.0)
    }
    pub(crate) fn resource_args(&self,name:&str) -> Option<&[Value]> {
        self.resource_args[self.entry(name)?.0].as_deref()
    }
    pub(crate) fn resource_is_placeholder(&self,name:&str) -> bool {
        self.entry(name).is_some_and(|r|r.1[0]!=0)
    }
    pub(crate) fn resource_reads_store(&self,name:&str) -> bool {
        self.entry(name).is_some_and(|r|r.1[1]!=0)
    }
    pub(crate) fn resource_draws_entropy(&self,name:&str) -> bool {
        self.entry(name).is_some_and(|r|r.1[2]!=0)
    }
