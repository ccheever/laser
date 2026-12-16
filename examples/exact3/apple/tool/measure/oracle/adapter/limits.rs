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
fn grow_tape(events:&mut Vec<u32>)->Result<()> {
    let next=k::at_measure_next_capacity(events.len() as u32).unwrap() as usize;
    if next==events.len(){return Err("ledger storage exhausted".into())}
    events.resize(next,0);
    Ok(())
}
fn settings(s:&str)->Result<Ratchets>{
    let mut d=[0;4];
    let mut events=vec![];
    let mut keys=vec![0;s.len()];
    let status=loop {
        let tag=k::at_measure_config(s.as_bytes(),&mut events,&mut keys,&mut d).unwrap();
        if tag!=2 {break tag}
        grow_tape(&mut events)?;
    };
    if status!=0 {return Err("read apple/ratchets.toml: invalid limits".into())}
    Ok(Ratchets{device:DeviceDebt{hello:HelloDebt{owed:(d[2]!=0).then_some(d[3])}},
        applier_lines:d[0] as usize,swift_lines:d[1] as usize})
}
fn engine_interim(s:&str)->Result<bool>{
    let mut events=vec![];
    let mut keys=vec![0;s.len()];
    loop {
        match k::at_measure_interim(s.as_bytes(),&mut events,&mut keys).unwrap(){
            0=>return Ok(false),1=>return Ok(true),3=>grow_tape(&mut events)?,_=>return Err("invalid pieces.toml".into())
        }
    }
}
fn measure_limits(text:&str)->Result<Vec<u8>>{
let mut events=vec![];
let mut keys=vec![0;text.len()];
let mut buf=vec![0;text.len()];
loop{
    let n=k::at_measure_limits(text.as_bytes(),&mut events,&mut keys,&mut buf).unwrap();
    if n== -4294967297{grow_tape(&mut events)?; continue}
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
