    fn lookup(&self,op:u32,key:u32)->Option<u32>{
        let loan=crate::scope_loan::pack(self.frames,op,key);
        let mut d=[0;4];
        match cli_k::cli_bake_scope(&loan,&mut d).unwrap(){
            0=>None,
            4=>Some(u32::from_le_bytes(d)),
            _=>panic!("invalid K scope"),
        }
    }
    fn component_arg(&self,derive:u32)->Option<(usize,&'a Code,Option<&'a Value>)>{
        let i=self.lookup(6,derive)? as usize;
        let BakeFrame::ComponentUse{args,values,..}=&self.frames[i] else{unreachable!()};
        Some((i,&args[&derive],values.get(&derive)))
    }
    fn owner_slot(&self,id:u32)->Option<&'a Value>{
        Some(&self.frames[self.lookup(5,id)? as usize].slots()[&id])
    }
