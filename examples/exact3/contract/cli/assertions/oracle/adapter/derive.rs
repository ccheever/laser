pub(crate) struct PureAssertScope<'a> {
    pub(crate) plan:&'a Plan,
    memo:Vec<u32>,
    values:Payloads,
}
impl<'a> PureAssertScope<'a> {
    pub(crate) fn new(plan:&'a Plan)->Self {
        let n=plan.derives.len();
        let mut scope=Self{plan,memo:vec![0;3+2*n],values:Payloads::new(n)};
        scope.request(0,0,0,0,b"",true);
        scope
    }
    fn request(&mut self,op:u32,index:u32,code:u32,pc:usize,name:&[u8],ok:bool)->[u32;2] {
        let mut answer=[0;2];
        assert!(cli_k::cli_constant(op,index,code,pc.try_into().unwrap(),name,ok,&mut self.memo,&mut answer).unwrap());
        answer
    }
}
impl EvalScope for PureAssertScope<'_> {
    fn slot(&mut self,slot:SlotsId,pc:usize)->Result<Value,Trap> {
        let row=self.plan.slots.get(slot.0 as usize);
        let name=row.map_or("",|r|self.plan.str(r.name));
        let answer=self.request(1,slot.0,row.map_or(u32::MAX,|_|slot.0),pc,name.as_bytes(),true);
        let [4,id]=answer else {return Err(Trap::Malformed{pc:answer[1] as usize})};
        let steps=exact_core_eval::lower(self.plan.code(self.plan.slots[id as usize].init))
            .map_err(|_|Trap::Malformed{pc})?;
        exact_core_eval::run(&steps,self.plan,&mut Self::new(self.plan))
    }
    fn derive(&mut self,index:u32,pc:usize)->Result<Value,Trap> {
        if let [0,id]=self.request(2,index,0,pc,b"",true) {
            return self.values.get(id).ok_or(Trap::Malformed{pc})
        }
        let row=self.plan.derives.get(index as usize);
        let name=row.map_or("",|r|self.plan.str(r.name));
        let answer=self.request(3,index,row.map_or(u32::MAX,|_|index),pc,name.as_bytes(),true);
        let [4,id]=answer else {return Err(Trap::Malformed{pc:answer[1] as usize})};
        let result=exact_core_eval::lower(self.plan.code(self.plan.derives[id as usize].body))
            .map_err(|_|Trap::Malformed{pc})
            .and_then(|steps|exact_core_eval::run(&steps,self.plan,self));
        let answer=self.request(4,index,0,pc,b"",result.is_ok());
        let value=result?;
        let [0,id]=answer else {return Err(Trap::Malformed{pc:answer[1] as usize})};
        self.values.put(id,&value);
        Ok(value)
    }
