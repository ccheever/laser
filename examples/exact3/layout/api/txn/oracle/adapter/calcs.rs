// CalcValue has private comparison children. Convert the prefix here,
// leaving dimensions, folding, invalid values and headers to K.
fn txn_term(v:&CalcValue, out:&mut Vec<txn_k::LaCalcInstruction>) {
    let mut term=txn_k::LaCalcInstruction::default();
    match v {
        CalcValue::Linear(e)=>{
            let [lo,hi,p]=e.percent.txn_bits();
            term.literal=txn_k::LaCalcBits{px:e.px.to_bits(),fraction:e.fraction.to_bits(),
                coefficient:u64::from(lo)|(u64::from(hi)<<32),exponent:p as i32};
        }
        CalcValue::Number(x)=>{term.code=1;term.literal.px=x.to_bits();}
        CalcValue::Compare(c)=>{
            term.code=(match c.operation {
                Operation::Function(f)=>2+f as u32, Operation::Binary(op)=>5+op as u32,
            }) | ((c.arguments.len() as u32)<<8);
            out.push(term);
            for child in &c.arguments {txn_term(child,out);}
            return;
        }
    }
    out.push(term);
}
impl CalcTable {
    pub(crate) fn txn_install(&mut self,v:CalcValue,strict:bool,linear:bool)->Result<CalcId,&'static str> {
        let mut program=Vec::new();
        txn_term(&v,&mut program);
        let start=self.txn_rows.len();
        let count=(start/7).try_into().expect("calc table exhausted");
        self.txn_rows.resize(start+7*program.len(),0);
        let reply=txn_k::la_txn_install_calc(count,self.compare.is_some(),strict,linear,
            &program,&mut self.txn_rows[start..]).unwrap();
        if reply&255!=0 {
            self.txn_rows.truncate(start);
            return match reply&255 {1=>Err("calc"),2=>Err("calc-type"),_=>panic!("calc table exhausted")};
        }
        self.txn_rows.truncate((reply>>32) as usize*7);
        // Keep the borrowed public &CalcExpression projection stable.
        for r in self.txn_rows[start..].chunks_exact(7) {
            let pair=|i:usize|f64::from_bits(u64::from(r[i])|(u64::from(r[i+1])<<32));
            self.expressions.push(CalcExpression{px:pair(0),fraction:pair(2),
                percent:crate::AuthoredPercentage::txn_from(r[4],r[5],r[6])});
        }
        if reply&256!=0 {self.compare=Some(resolve_comparison);}
        Ok(CalcId(count))
    }
}
