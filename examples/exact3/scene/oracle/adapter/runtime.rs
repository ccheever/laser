    fn project(&self,table:&Value,mode:u32)->Value {
        let flags=[self.admission,self.native,self.typography,self.images,self.vectors,self.tier2_text];
        let mask=flags.into_iter().enumerate().fold(0u64,|m,(i,flag)|m|((flag as u64)<<i));
        vector_build::project(table,mode,mask)
    }
    fn vectors(&self,table:&Value)->Value {self.project(table,3)}
    fn filter(&self,table:&mut Value){*table=self.project(table,4)}
    fn reader_table(&self,table:Value)->Value {self.project(&table,5)}
}
