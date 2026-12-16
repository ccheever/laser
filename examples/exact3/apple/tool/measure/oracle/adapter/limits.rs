struct Input<'a>(&'a [u8]);
impl Input<'_>{
    fn take(&mut self,n:usize)->&[u8]{
        let (first,rest)=self.0.split_at(n);
        self.0=rest;
        first
    }
    fn index(&mut self)->usize{u32::from_le_bytes(self.take(4).try_into().unwrap()) as usize}
    fn number(&mut self)->u64{u64::from_le_bytes(self.take(8).try_into().unwrap())}
    fn name(&mut self)->String{
        let len=self.index();
        String::from_utf8(self.take(len).into()).unwrap()
    }
}
fn settings(s:&str)->Result<Ratchets>{
    let mut d=[0;4];
    let status=k::at_measure_config(s.as_bytes(),&mut vec![0;16*(s.len()+2)],&mut vec![0;s.len()],&mut d).unwrap();
    if status!=0 {return Err("read apple/ratchets.toml: invalid limits".into())}
    Ok(Ratchets{device:DeviceDebt{hello:HelloDebt{owed:(d[2]!=0).then_some(d[3])}},
        applier_lines:d[0] as usize,swift_lines:d[1] as usize})
}
fn engine_interim(s:&str)->Result<bool>{
    match k::at_measure_interim(s.as_bytes(),&mut vec![0;16*(s.len()+2)],&mut vec![0;s.len()]).unwrap(){
        0=>Ok(false),1=>Ok(true),_=>Err("invalid pieces.toml".into())
    }
}
fn measure_limits(text:&str)->Result<Vec<u8>>{
let mut events=vec![0;16*(text.len()+2)];
let mut keys=vec![0;text.len()];
let mut buf=vec![0;text.len()];
loop{
    let n=k::at_measure_limits(text.as_bytes(),&mut events,&mut keys,&mut buf).unwrap();
    if n< -(u32::MAX as i64){return Err("read apple/ledger.toml: invalid limits".into())}
    if n<0{
        buf.resize((-n) as usize,0);
        continue
    }
    buf.truncate(n as usize);
    break
}
if buf[0]==1{return Err(String::from_utf8(buf[1..].into()).unwrap().into())}
Ok(buf)
}
// -- fn parse_device_limits(
let buf=measure_limits(text)?;
let mut input=Input(&buf[1..]);
let mut products=BTreeMap::new();
while !input.0.is_empty(){
    let name=input.name();
    let executable_bytes=input.number();
    let bundle_bytes=input.number();
    let mut groups=Ledger::new();
    for _ in 0..input.index(){groups.insert(input.name(),input.number());}
    products.insert(name,ProductLimit{executable_bytes,bundle_bytes,groups});
}
Ok(products)
