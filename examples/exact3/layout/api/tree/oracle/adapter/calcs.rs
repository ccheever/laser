impl CalcExpression {
    pub(crate) fn tree_bits(self,code:u64)->[u64;5] {
        [code,self.px.to_bits(),self.fraction.to_bits(),self.percent.coefficient() as u64,
         self.percent.exponent as u32 as u64]
    }
}
impl CalcTable {
    fn session(&self)->u64 {self.header.as_ptr().addr() as u64}
    fn read_expression(&self,id:u32)->CalcExpression {
        let mut data=[0;4];
        assert!(tree_k::la_tree_calc_read(&*self.header,&self.rows,self.session(),id,&mut data).unwrap());
        CalcExpression{px:f64::from_bits(data[0]),fraction:f64::from_bits(data[1]),
            percent:AuthoredPercentage::from_parts(data[2] as i64,data[3] as i32)}
    }
    pub(crate) fn install_program(&mut self,src:&[u64],mode:u32)->Result<CalcId,&'static str>{
        let session=self.session();
        let mut result=[0;2];
        self.rows.resize((self.expressions.len()+src.len()/5)*7,0);
        assert!(tree_k::la_tree_calculation(&mut *self.header,&mut self.rows,session,src,mode,&mut result).unwrap(),
                "calc table exhausted");
        self.rows.truncate(self.header[1] as usize*7);
        if result[1]!=0 {return Err("calc-type")}
        // The public Rust API returns &CalcExpression. Materialize only
        // new rows and only from the committed K prefix.
        while self.expressions.len()<self.header[1] as usize {
            self.expressions.push(self.read_expression(self.expressions.len() as u32));
        }
        Ok(CalcId(result[0]))
    }
    pub(crate) fn pop_row(&mut self,checkpoint:usize) {
        let session=self.session();
        assert!(tree_k::la_tree_calc_pop(&mut *self.header,session,checkpoint.try_into().unwrap()).unwrap());
        self.expressions.truncate(self.header[1] as usize);
        self.rows.truncate(self.expressions.len()*7);
    }
}
