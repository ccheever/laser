# Run in the overlay builder. Only the scratch paths are writable here.
p=source/'codec.rs'
s=p.read_text()
s=body(s,'pub fn take(&mut self, n:', '''let start=self.at;
    let end=gd_ffi::gd_advance(self.bytes.len() as u64,start as u64,n as u64).unwrap();
    if end==u64::MAX {return Err(DecodeError::End{at:self.bytes.len()})}
    self.at=usize::try_from(end).unwrap();
    Ok(&self.bytes[start..self.at])''')
for name,op in [('len',1),('count',2)]:
    s=body(s,f'pub fn {name}(&mut self) -> Result<usize,',f'''let start=self.at;
    let (lent,beyond)=window(self.rest());
    let value=gd_ffi::gd_boundary(lent,0,{op},beyond).unwrap();
    self.at+=value.pos as usize;
    status_at(value,start)?;
    Ok(value.written as usize)''')
s=body(s,'pub fn bool(&mut self) -> Result<bool,','''let start=self.at;
    let rest=self.rest();
    let result=gd_ffi::gd_inspect(&rest[..rest.len().min(1)],0,0).unwrap();
    self.at+=result.pos as usize;
    status_at(result,start)?;
    Ok(result.ty!=0)''')
s=body(s,'pub fn bytes(&mut self) -> Result<','self.gd_span(3)')
s=body(s,'pub fn str(&mut self) -> Result<','Ok(std::str::from_utf8(self.gd_span(4)?).unwrap())')
s=body(s,'pub fn finish(&self) -> Result<(),','''let rest=self.rest();
    status_at(gd_ffi::gd_boundary(&rest[..rest.len().min(1)],0,6,0).unwrap(),self.at)''')
s=s.replace('bytes: self.bytes()?,','bytes: self.gd_span(5)?,')
s+='''
impl<'a> Reader<'a>{
    pub(crate) fn byte_list(&mut self)->Result<&'a[u8],DecodeError>{ self.gd_span(8) }
    fn gd_span(&mut self,op:u32)->Result<&'a[u8],DecodeError>{
        let start=self.at;
        let (lent,beyond)=window(self.rest());
        let span=gd_ffi::gd_boundary(lent,0,op,beyond).unwrap();
        if span.code==8 {
            // The span runs past the window: K checks it lent alone.
            let begin=start+span.pos as usize;
            let alone=&self.bytes[begin..begin+span.written as usize];
            let whole=gd_ffi::gd_boundary(alone,0,7,u64::from(op==4)).unwrap();
            self.at=begin+whole.pos as usize;
            status_at(whole,start)?;
            return Ok(alone);
        }
        self.at+=span.pos as usize;
        status_at(span,start)?;
        Ok(&self.bytes[self.at-span.written as usize..self.at])
    }
}
'''
for name,kind,arg in [('raw',0,'bytes'),('bytes',1,'bytes'),('str',2,'s.as_bytes()')]:
    s=body(s,f'pub fn {name}(&mut self, ',f'''let data={arg};
    let _=crate::codec::index(data.len());
    let start=self.bytes.len();
    self.bytes.resize(start+data.len()+{0 if kind==0 else 4},0);
    let n=gd_ffi::gd_append(&mut self.bytes[start..],data,{kind}).unwrap();
    assert_eq!(n as usize,self.bytes.len()-start);''')
s=body(s,'fn close_section(&mut self, at:', '''let size=self.bytes.len()-at-4;
    if !gd_ffi::gd_limit(size as u64).unwrap(){panic!("a section fits in 32 bits: {:?}",u32::try_from(size).unwrap_err());}
    let end=crate::codec::index(self.bytes.len());
    assert!(gd_ffi::gd_section_size(&mut self.bytes,crate::codec::index(at),end).unwrap());''')
s=body(s,'fn fmt(&self, f:', '''use DecodeError::*;
    let mut r=gd_ffi::GDReader::default();
    let mut reason="";
    let (mut offset,mut length)=(0,0);
    r.code=match *self{
      End{at}=>{offset=at as u64;1},
      Invalid{at,what}=>{offset=at as u64;reason=what;2},
      UnknownField{ty,tag}=>{r.ty=ty;r.tag=tag;3},
      MissingField{ty,tag}=>{r.ty=ty;r.tag=tag;4},
      UnknownVariant{ty,tag}=>{r.ty=ty;r.tag=tag;5},
      TooLong{capacity,len}=>{offset=capacity as u64;length=len as u64;6},
      Reshaped{ty}=>{r.ty=ty;7},
    };
    let mut buf=vec![0;256+reason.len()];
    let len=gd_ffi::gd_describe(&r,offset,length,reason.as_bytes(),&mut buf).unwrap();
    f.write_str(std::str::from_utf8(&buf[..len as usize]).unwrap())''')
s=s.replace('pub struct Wire {','pub struct Wire {\n    table:Vec<u64>,\n    skips:Vec<crate::Shape>,')
s=body(s,'pub fn record_fields(','''let mut ids=Vec::with_capacity(fields.len()*2);
    for field in fields{
        ids.push(field.tag as u64);
        let id=field.skip.as_ref().map_or(0,|shape|{
            let slot=self.skips.iter().position(|x|x==shape).unwrap_or_else(||{
                self.skips.push(shape.clone());self.skips.len()-1
            });
            slot as u64+1
        });
        ids.push(id);
    }
    let n=self.table.len();
    self.table.resize(n+2+ids.len(),0);
    let r=gd_ffi::gd_wire_add(&mut self.table,crate::codec::index(n),ty,&ids).unwrap();
    self.table.truncate(r.written as usize);
    status(r)?;
    if self.table.len()!=n{self.records.push((ty,fields.into()));}
    Ok(())''')
s=body(s,'pub fn saved_fields(','''let wire=self.wire?;
    let i=gd_ffi::gd_wire_lookup(&wire.table,ty).unwrap();
    wire.records.get(i as usize).map(|entry|entry.1.clone())''')
p.write_text(s)
