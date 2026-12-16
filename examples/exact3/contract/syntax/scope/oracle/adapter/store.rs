fn grow(size:usize)->usize {
    let n=size.saturating_mul(2).min(u32::MAX as usize);
    assert!(n>size,"single syntax loan is full");
    n
}
impl Store {
    fn tag(&self,id:u32)->u32{self.rows[id as usize*4+1]}
    fn word(&mut self,s:&str)->u32 {
        let id=wire_append(self.ranges.len(),2).0/2;
        let (lo,hi)=wire_append(self.bytes.len(),s.len());
        self.ranges.extend([lo,hi]);
        self.bytes.extend(s.as_bytes());
        id
    }
    fn text(&self,id:u32)->&str{
        let i=id as usize*2;
        std::str::from_utf8(&self.bytes[self.ranges[i] as usize..self.ranges[i+1] as usize]).unwrap()
    }
    fn string(&self,id:u32)->String{self.text(id).to_string()}
    fn reserve(&mut self,unit:u32,extra:usize)->[u32;4]{
        let meta=[(self.ranges.len()/2).try_into().unwrap(),self.bytes.len().try_into().unwrap(),unit,0];
        let limit=u32::MAX as usize;
        self.ranges.resize(self.ranges.len().saturating_add(extra.saturating_mul(2)).min(limit-1),0);
        self.bytes.resize(self.bytes.len().saturating_add(extra).min(limit),0);
        meta
    }
    fn error(&self,row:&[u32])->SyntaxError{
        let id=match row[0] {
            10=>"contract-timeline-quoted",11=>"contract-timeline-unknown",
            12=>"contract-use-missing",13=>"contract-animation-ambiguous",
            _=>unreachable!()
        };
        let mut span=self.spans[&row[2]];
        if row[3]!=0 {span=span.token();}
        SyntaxError{id,message:self.string(row[1]),span}
    }
}
impl Wire for Span {
    fn pack(&self,d:&mut Store)->u32{
        let id=d.row(2,0,&[self.line,self.col,self.end_col,self.source_id,self.expression.map_or(0,|x|x.get())]);
        d.spans.insert(id,*self);
        id
    }
    fn apply(&mut self,d:&Store,id:u32){
        *self=Span{line:d.field(id,0),col:d.field(id,1),end_col:d.field(id,2),source_id:d.field(id,3),expression:std::num::NonZeroU32::new(d.field(id,4))};
    }
}
impl Wire for String {
    fn pack(&self,d:&mut Store)->u32{d.word(self)}
    fn apply(&mut self,d:&Store,id:u32){
        let s=d.text(id);
        if s!=self {*self=s.to_owned();}
    }
}
impl Wire for bool{
    fn pack(&self,_:&mut Store)->u32{*self as u32}
    fn apply(&mut self,_:&Store,_:u32){}
}
impl Wire for u32{
    fn pack(&self,_:&mut Store)->u32{*self}
    fn apply(&mut self,_:&Store,_:u32){}
}
impl Wire for f64{
    fn pack(&self,_:&mut Store)->u32{NIL}
    fn apply(&mut self,_:&Store,_:u32){}
}
