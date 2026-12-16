use crate::vnext::Payloads;

struct ScenarioLoan {
    count:u32,
    plan:Vec<u32>,
    saved:std::cell::RefCell<Vec<u32>>,
    values:Payloads,
    code:Vec<Option<Rc<[Step]>>>,
}
impl ScenarioLoan {
    fn call(&self,op:u32,index:u32,arg:u32,pc:usize,ok:bool,ids:&[u32])->Option<[u64;4]> {
        let mut answer=[0;4];
        cli_k::cli_machine(op,self.count,index,arg,pc as u64,ok,&self.plan,ids,
            &mut self.saved.borrow_mut(),&mut answer).unwrap().then_some(answer)
    }
    fn query(&self,op:u32,index:u32,pc:usize,ids:&[u32])->Result<u32,Trap> {
        let [status,id,value,pc]=self.call(op,index,0,pc,true,ids).unwrap();
        let pc=pc as usize;
        match status {
            0=>Ok(value as u32),
            3=>Err(Trap::BadParam{pc,index:id as u16}),
            4=>Err(Trap::WriteNotDeclared{pc,slot:id as u32}),
            _=>Err(Trap::Malformed{pc}),
        }
    }
}

struct PureScenario {
    plan:Plan,
    loan:ScenarioLoan,
    projection:Option<Value>,
}
struct PureScope<'a> {
    loan:&'a mut ScenarioLoan,
    params:&'a [Value],
}

impl Scope for PureScope<'_> {
    fn slot(&mut self, slot:SlotsId, pc:usize) -> Result<Value,Trap> {
        self.loan.values.get(self.loan.query(1,slot.0,pc,&[])?).ok_or(Trap::Malformed{pc})
    }
    fn derive(&mut self, index:u32, pc:usize) -> Result<Value,Trap> {
        self.loan.values.get(self.loan.query(2,index,pc,&[])?).ok_or(Trap::Malformed{pc})
    }
    fn executable(&self,id:u32)->Option<Rc<[Step]>> {
        self.loan.code[self.loan.query(3,id,0,&[]).ok()? as usize].clone()
    }
    fn cut(&self,region:Option<u32>)->Option<u16> {
        self.loan.query(4,region.map_or(u32::MAX, |_|0),0,&[]).ok().map(|n|n as u16)
    }
    fn param(&self,index:u16,pc:usize)->Result<Value,Trap> {
        let ids:Vec<_>=(0..self.params.len() as u32).collect();
        let i=self.loan.query(5,index as u32,pc,&ids)?;
        Ok(self.params[i as usize].clone())
    }
    fn store(&mut self,slot:SlotsId,val:Value,pc:usize)->Result<(),Trap> {
        let id=self.loan.query(6,slot.0,pc,&[])?;
        self.loan.values.put(id,&val);
        Ok(())
    }
}

impl PureScenario {
    fn boot(plan:Plan)->Result<Self,String> {
        let code:Vec<Option<Rc<[Step]>>>=plan.derives.iter()
            .map(|d| lower(plan.code(d.body)).ok().map(Rc::from)).collect();
        let mut fields=Vec::new();
        for row in &plan.slots {
            fields.extend([row.name.0,row.owner.map_or(u32::MAX,|_|0),row.init.offset]);
        }
        for (i,d) in plan.derives.iter().enumerate() {
            fields.extend([d.name.0,d.owner.map_or(u32::MAX,|_|0),code[i].as_ref().map_or(u32::MAX,|_|i as u32)]);
        }
        let n=fields.len()/3;
        let mut loan=ScenarioLoan{count:plan.slots.len() as u32,plan:fields,
            saved:std::cell::RefCell::new(vec![0;4+n*3]),values:Payloads::slots(n),code};
        loan.call(0,0,0,0,true,&[]).unwrap();
        for (i,slot) in plan.slots.iter().enumerate() {
            if slot.init.len==0 {continue}
            let steps=lower(plan.code(slot.init))?;
            let val=run(&steps,&plan,&mut PureScope{loan:&mut loan,params:&[]}).map_err(|t|format!("{t:?}"))?;
            if !val.conforms(&plan,slot.ty) {
                return Err(format!("slot `{}` initial value does not conform to its declared type",plan.str(slot.name)));
            }
            loan.values.put(i as u32,&val);
        }
        let mut scenario=Self{plan,loan,projection:None};
        scenario.recompute_derives()?;
        Ok(scenario)
    }

    fn recompute_derives(&mut self)->Result<(),String> {
        assert_eq!(self.loan.call(8,0,1,0,true,&[]).unwrap()[0],0);
        loop {
            let i=self.loan.query(9,0,0,&[]).unwrap();
            if i==u32::MAX {break}
            let d=&self.plan.derives[i as usize];
            let steps=self.loan.code[i as usize].clone().unwrap();
            let result=run(&steps,&self.plan,&mut PureScope{loan:&mut self.loan,params:&[]});
            let valid=result.as_ref().is_ok_and(|v|v.conforms(&self.plan,d.ty));
            let answer=self.loan.call(10,i,0,0,valid,&[]).unwrap();
            let val=result.map_err(|t|format!("{t:?}"))?;
            if answer[0]!=0 {
                return Err(format!("derive `{}` value does not conform to its declared type",self.plan.str(d.name)));
            }
            self.loan.values.put(answer[2] as u32,&val);
        }
        self.loan.call(11,0,0,0,true,&[]).unwrap();
        self.loan.values=self.loan.values.snapshot(&self.loan.saved.borrow()[2..]);
        Ok(())
    }

    fn find(&self,op:u32,name:&str)->Option<Value> {
        let key=self.plan.strings.iter().position(|s|s==name).map_or(u32::MAX,|i|i as u32);
        self.loan.values.get(self.loan.query(op,key,0,&[]).unwrap())
    }
    fn slot(&mut self,name:&str)->Option<&Value> {
        self.projection=self.find(12,name);
        self.projection.as_ref()
    }
    fn derive(&self,name:&str)->Option<Value> { self.find(13,name) }
