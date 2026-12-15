use exact_delivery::{FaultRecord, FaultKind, SymbolArchive, SymbolLocation};
#[derive(Default)]
pub struct SiteInput<'a>{
    pub kind:u32,pub module:u32,pub ids:Vec<u32>,pub keys:Vec<u8>,pub locations:Vec<SymbolLocation>,
    pub code:&'a str,pub number:u64,pub reason:u32,pub exits:u32
}
impl<'a> SiteInput<'a>{
    pub fn from(record:&'a FaultRecord,archive:&SymbolArchive)->Self {
        let mut s=Self::default();
        match &record.fault {
            FaultKind::ContractPlanSite{site_id,refusal_code}=>{
                s.ids.push(*site_id);
                s.code=refusal_code;
                for (id,loc) in &archive.plan_sites{
                    s.keys.extend(id.to_le_bytes());
                    s.locations.push(loc.clone());
                }
            },
            FaultKind::IbexBytecode{module_id,bytecode_offsets,error_code}=>{
                s.kind=1;
                s.module=*module_id;
                s.ids=bytecode_offsets.clone();
                s.code=error_code;
                for (key,loc) in &archive.ibex_offsets{
                    s.keys.extend(u32::try_from(key.len()).unwrap().to_le_bytes());
                    s.keys.extend(key.as_bytes());
                    s.locations.push(loc.clone());
                }
            },
            FaultKind::RustPanic{file_id,line,column}=>{
                s.kind=2;
                s.ids.push(*file_id);
                for (id,file) in &archive.rust_files{
                    s.keys.extend(id.to_le_bytes());
                    s.locations.push(SymbolLocation{file:file.clone(),line:*line,column:*column,symbol:None});
                }
            },
            FaultKind::GameFatal{frame,site_id,code}=>{
                s.kind=3;
                s.ids.push(*site_id);
                s.code=code;
                s.number=*frame;
                for (id,loc) in &archive.game_sites{
                    s.keys.extend(id.to_le_bytes());
                    s.locations.push(loc.clone());
                }
            },
            FaultKind::OtaRollback(ev)=>{
                s.kind=4;
                s.number=ev.demoted_release.sequence;
                s.reason=ev.reason as u32;
                s.exits=ev.abnormal_exit_count;
            }
        }
        s
    }
}
