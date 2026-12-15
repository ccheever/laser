use delivery_k::faults as k;
#[derive(Clone,Debug)]
struct Slots<T> {
    state:[u64;4],
    slots:Vec<Option<T>>,
}
impl<T> Slots<T> {
    fn new(capacity:usize)->Self{
        let mut state=[0;4];
        k::del_queue(&mut state,0,capacity as u64).unwrap();
        Self{state,slots:vec![]}
    }
    fn push(&mut self,value:T){
        let index=k::del_queue(&mut self.state,1,0).unwrap();
        self.slots.resize_with(self.state[3] as usize,||None);
        self.slots[index as usize]=Some(value);
    }
    fn take(&mut self)->Vec<T>{
        let mut records=Vec::with_capacity(self.state[2] as usize);
        loop{
            let i=k::del_queue(&mut self.state,2,0).unwrap();
            if i==u64::MAX{return records;}
            records.push(self.slots[i as usize].take().unwrap());
        }
    }
}

#[derive(Clone,Debug)]
pub struct FaultSinkQueue(Slots<FaultRecord>);
impl FaultSinkQueue{
    pub fn new(capacity:usize)->Self{Self(Slots::new(capacity))}
    pub fn push(&mut self,record:FaultRecord){self.0.push(record)}
    pub fn drain(&mut self)->Vec<FaultRecord>{self.0.take()}
    pub fn len(&self)->usize{self.0.state[2] as usize}
    pub fn is_empty(&self)->bool{self.len()==0}
}
#[derive(Clone,Debug)]
pub struct TelemetryRing(Slots<TelemetrySample>);
impl TelemetryRing{
    pub fn new(capacity:usize)->Self{Self(Slots::new(capacity))}
    pub fn record(&mut self,sample:TelemetrySample){self.0.push(sample)}
    pub fn flush(&mut self)->Vec<TelemetrySample>{self.0.take()}
}

pub fn symbolicate(record:&FaultRecord,archive:&SymbolArchive)->Result<SymbolicatedFault,SymbolicationError>{
    let id=&record.identity;
    match k::del_identity(id.bundle_digest.as_bytes(),id.binary_digest.as_bytes(),
        archive.bundle_digest.as_bytes(),archive.binary_digest.as_bytes()).unwrap(){
        0=>{},
        1=>return Err(SymbolicationError::BundleDigestMismatch{expected:archive.bundle_digest.clone(),got:id.bundle_digest.clone()}),
        2=>return Err(SymbolicationError::BinaryDigestMismatch{expected:archive.binary_digest.clone(),got:id.binary_digest.clone()}),
        _=>unreachable!(),
    }
    let mut s=packet::SiteInput::from(record,archive);
    let mut count=[0];
    let request=k::del_fault_request(s.kind,u32::try_from(s.ids.len()).expect("delivery count exceeds the u32 ABI"),&mut count).unwrap();
    s.load(request,record,archive);
    let mut ordinals=vec![0;count[0] as usize];
    let n=k::del_sites(s.kind,s.module,count[0],&s.ids,&s.keys,&mut ordinals).unwrap() as usize;
    let mut dst=vec![0;128+s.code.len()];
    if n!=s.ids.len(){
        let len=k::del_unknown(s.kind,s.module,s.ids[n],&mut dst).unwrap();
        dst.truncate(len as usize);
        return Err(SymbolicationError::UnknownSite(String::from_utf8(dst).unwrap()));
    }
    let len=k::del_summary(s.kind,s.code.as_bytes(),s.number,s.reason,s.exits,&mut dst).unwrap();
    dst.truncate(len as usize);
    Ok(SymbolicatedFault{
        release_id:id.release_id.clone(),
        summary:String::from_utf8(dst).unwrap(),
        frames:ordinals.into_iter().map(|i|s.locations[i as usize].clone()).collect()
    })
}
