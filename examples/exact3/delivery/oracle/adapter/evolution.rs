include!("evolution_packet.rs");

impl SafeModeRefusal {
    pub fn check_embedded(on_disk_schema:u32,embedded_min_read:u32,embedded_max_read:u32) -> Option<Self> {
        let mut buf=[0;256];
        let n=delivery_k::evolution::del_safe_mode(on_disk_schema,embedded_min_read,embedded_max_read,&mut buf).unwrap();
        (n>0).then(||Self{on_disk_schema,embedded_min_read,embedded_max_read,
            remediation:String::from_utf8(buf[..n as usize].to_vec()).unwrap()})
    }
}
pub fn check_plan_format_contract(h:&PlanFormatContract,b:&PlanTableRequirements) -> Result<(),String>{
    let (v,at)=contract(h,b);
    let mut d=[0];
    Err(match delivery_k::evolution::del_plan(&v,at,&mut d).unwrap(){
        0=>return Ok(()),
        1=>format!("plan format version {} != host {}",b.format_version,h.format_version),
        2=>format!("plan core digest {} != host {}",b.core_digest,h.core_digest),
        3=>format!("invalid host admitted_tables_mask {:?}",h.admitted_tables_mask),
        4=>format!("invalid bundle required_tables_mask {:?}",b.required_tables_mask),
        5=>format!("unadmitted Format-7 table id {}",d[0]),
        6=>{
            let (key,digest)=b.optional_table_digests.iter().nth(d[0] as usize).unwrap();
            format!("optional table {key} digest mismatch ({digest})")
        },
        _=>unreachable!(),
    })
}
fn verdict(v: Vec<u8>)->Result<OtaEvolutionVerdict,EvolutionRefusal>{
    let mut d=[0;4];
    let code=delivery_k::evolution::del_evolution(&v,&mut d).unwrap();
    let surface=||match d[0]{
        0=>"byte_store".into(),
        1=>"game_save".into(),
        2=>format!("collection.{}.shape",get(&v,d[1])),
        3=>format!("collection.{}.outbox_ops",get(&v,d[1])),
        4=>format!("collection.{}",get(&v,d[1])),
        _=>unreachable!(),
    };
    use EvolutionRefusal::*;
    match code {
        0=>Ok(OtaEvolutionVerdict::RollbackSafe),
        1=>Ok(OtaEvolutionVerdict::AdmittedWithStagedRecovery),
        2=>Err(InvalidRange{surface:surface()}),
        3=>Err(BetaSourcedCollectionChange{collection:get(&v,d[1]).into()}),
        4=>Err(RequiresStagedRecovery{surface:surface(),recovery_max_reader:d[2],candidate_written:d[3]}),
        5=>Err(RemovedPersistedSurface{surface:surface()}),
        _=>unreachable!(),
    }
}
pub fn check_beta_ota_evolution(a:&EvolutionManifest,b:&EvolutionManifest)->Result<OtaEvolutionVerdict,EvolutionRefusal>{
    verdict(encode(true,a,b,None))
}
pub fn check_ga_ota_evolution(bridge:Option<&EvolutionManifest>,a:&EvolutionManifest,b:&EvolutionManifest)->Result<OtaEvolutionVerdict,EvolutionRefusal>{
    verdict(encode(false,a,b,bridge))
}
