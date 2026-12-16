use delivery_k::faults as k;
use k::DelEvent;

#[derive(Clone,Debug)]
struct Slots<T> {
    state:[u64;5],
    rows:Vec<DelEvent>,
    loans:Vec<Option<T>>,
}

impl<T> Slots<T> {
    fn new(capacity:usize)->Self{
        let mut state=[0;5];
        k::del_queue(&mut state,0,capacity as u64,0,&mut [],&mut [DelEvent::default()]).unwrap();
        Self{state,rows:Vec::new(),loans:Vec::new()}
    }

    fn push(&mut self,mut row:DelEvent,loan:T){
        let mut base=0;
        for _ in 0..2 {
            let end=self.rows.len().min(base+4096);
            let slot=k::del_queue(&mut self.state,1,0,base as u64,&mut self.rows[base..end],
                                  std::slice::from_mut(&mut row)).unwrap() as usize;
            if self.state[4]==0 {
                self.loans[slot]=Some(loan);
                return
            }
            if self.rows.len()<=slot {
                self.rows.resize(slot+1,DelEvent::default());
                self.loans.resize_with(slot+1,||None);
            }
            base=slot;
        }
        unreachable!()
    }

    fn take(&mut self)->Option<(DelEvent,T)>{
        let mut base=0;
        let mut row=DelEvent::default();
        for _ in 0..2 {
            let end=self.rows.len().min(base+4096);
            let slot=k::del_queue(&mut self.state,2,0,base as u64,&mut self.rows[base..end],
                                  std::slice::from_mut(&mut row)).unwrap();
            if slot==u64::MAX{return None;}
            if self.state[4]==0{return Some((row,self.loans[slot as usize].take().unwrap()));}
            base=slot as usize;
        }
        unreachable!()
    }
}

#[derive(Clone,Debug)]
struct FaultLoan {
    identity:ReleaseIdentity,
    text:String,
    offsets:Vec<u32>,
    rollback:Option<(crate::ReleaseId,crate::ActiveRelease,crate::RollbackReason)>,
}

#[derive(Clone,Debug)]
pub struct FaultSinkQueue(Slots<FaultLoan>);
impl FaultSinkQueue{
    pub fn new(capacity:usize)->Self{Self(Slots::new(capacity))}
    pub fn push(&mut self,record:FaultRecord){
        use FaultKind::*;
        let mut loan=FaultLoan{identity:record.identity,text:String::new(),offsets:Vec::new(),rollback:None};
        let mut row=DelEvent{time:record.timestamp_ms,..Default::default()};
        match record.fault {
            ContractPlanSite{site_id,refusal_code}=>{row.tag=1;row.a=site_id.into();loan.text=refusal_code;},
            IbexBytecode{module_id,bytecode_offsets,error_code}=>{
                row.tag=2;row.a=module_id.into();loan.offsets=bytecode_offsets;loan.text=error_code;
            },
            RustPanic{file_id,line,column}=>{row.tag=3;row.a=file_id.into();row.b=line.into();row.c=column.into();},
            GameFatal{frame,site_id,code}=>{row.tag=4;row.a=frame;row.b=site_id.into();loan.text=code;},
            OtaRollback(r)=>{
                row.tag=5;row.a=r.abnormal_exit_count.into();
                loan.rollback=Some((r.demoted_release,r.recovered_to,r.reason));
            },
        }
        self.0.push(row,loan)
    }
    pub fn drain(&mut self)->Vec<FaultRecord>{
        use FaultKind::*;
        std::iter::from_fn(||self.0.take()).map(|(r,h)|{
            let fault=match r.tag {
                1=>ContractPlanSite{site_id:r.a as u32,refusal_code:h.text},
                2=>IbexBytecode{module_id:r.a as u32,bytecode_offsets:h.offsets,error_code:h.text},
                3=>RustPanic{file_id:r.a as u32,line:r.b as u32,column:r.c as u32},
                4=>GameFatal{frame:r.a,site_id:r.b as u32,code:h.text},
                5=>{
                    let (demoted_release,recovered_to,reason)=h.rollback.unwrap();
                    OtaRollback(RollbackEvent{demoted_release,recovered_to,reason,abnormal_exit_count:r.a as u32})
                },
                _=>unreachable!(),
            };
            FaultRecord{identity:h.identity,timestamp_ms:r.time,fault}
        }).collect()
    }
    pub fn len(&self)->usize{self.0.state[2] as usize}
    pub fn is_empty(&self)->bool{self.len()==0}
}
#[derive(Clone,Debug)]
pub struct TelemetryRing(Slots<String>);
impl TelemetryRing{
    pub fn new(capacity:usize)->Self{Self(Slots::new(capacity))}
    pub fn record(&mut self,s:TelemetrySample){
        let field=|n:Option<u32>|n.map_or(u64::MAX,u64::from);
        let row=DelEvent{tag:6,time:0,a:s.cold_start_ms.into(),b:s.hitch_ratio_ppm.into(),
            c:s.memory_pressure_level.into(),d:s.ota_rollbacks.into(),late:field(s.game_late_frame_ppm),
            thermal:field(s.game_thermal_transitions),stalls:field(s.game_gpu_stalls),load:field(s.game_asset_load_p95_ms)};
        self.0.push(row,s.release_id)
    }
    pub fn flush(&mut self)->Vec<TelemetrySample>{
        std::iter::from_fn(||self.0.take()).map(|(r,release_id)|TelemetrySample{
            release_id,cold_start_ms:r.a as u32,hitch_ratio_ppm:r.b as u32,
            memory_pressure_level:r.c as u8,ota_rollbacks:r.d as u32,
            game_late_frame_ppm:u32::try_from(r.late).ok(),game_thermal_transitions:u32::try_from(r.thermal).ok(),
            game_gpu_stalls:u32::try_from(r.stalls).ok(),game_asset_load_p95_ms:u32::try_from(r.load).ok(),
        }).collect()
    }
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
