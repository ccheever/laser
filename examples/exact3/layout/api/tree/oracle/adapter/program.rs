// Project the bounded CalcValue input, preserving all authored bits.
impl CalcValue {
    fn prefix(&self,src:&mut Vec<u64>) {
        match self {
            Self::Linear(e)=>src.extend(e.tree_bits(0)),
            Self::Number(n)=>src.extend([1,n.to_bits(),0,0,0]),
            Self::Compare(c)=>{
                let tag=match c.operation {
                    Operation::Function(f)=>2+f as u64,
                    Operation::Binary(b)=>5+b as u64,
                };
                src.extend([tag|(c.arguments.len() as u64)<<8,0,0,0,0]);
                for arg in &c.arguments {arg.prefix(src)}
            }
        }
    }
}
impl CalcTable {
    fn install_value(&mut self,value:CalcValue,mode:u32)->Result<CalcId,&'static str> {
        let mut src=Vec::new();
        value.prefix(&mut src);
        let id=self.install_program(&src,mode)?;
        if self.header[2]!=0 {self.compare=Some(resolve_comparison)}
        Ok(id)
    }
}
