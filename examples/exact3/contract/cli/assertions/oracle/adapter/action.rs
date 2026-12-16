        let write_ids:Vec<_>=allowed_writes.iter().map(|s|s.0).collect();
        self.loan.call(7,expected as u32,params.len() as u32,0,true,&write_ids)
            .ok_or_else(||"invalid slot table".to_string())?;
        if let Err(t)=run(&steps,&self.plan,&mut PureScope{loan:&mut self.loan,params:&params}) {
            self.loan.call(8,0,1,0,false,&[]).unwrap();
            return Err(format!("{t:?}"));
        }
        for sid in allowed_writes {
            let slot=&self.plan.slots[sid.0 as usize];
            let id=self.loan.query(14,sid.0,0,&[]).unwrap();
            if !self.loan.values.get(id).unwrap().conforms(&self.plan,slot.ty) {
                self.loan.call(8,0,0,0,true,&[]).unwrap();
                return Err(format!("slot `{}` write does not conform to its declared type",self.plan.str(slot.name)));
            }
        }
        self.recompute_derives()
