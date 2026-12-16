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
    let code=delivery_k::evolution::del_plan(&v,at,&mut d).unwrap();
    if code==0 { return Ok(()); }
    let mut state=[0;3];
    let mut chunk=[0;256];
    let mut message=Vec::new();
    while state[0]!=9 {
        let n=delivery_k::evolution::del_plan_text(&v,at,code,d[0],&mut state,&mut chunk).unwrap();
        message.extend_from_slice(&chunk[..n as usize]);
    }
    Err(String::from_utf8(message).unwrap())
}
fn verdict(beta:bool,a:&EvolutionManifest,b:&EvolutionManifest,bridge:Option<&EvolutionManifest>)->Result<OtaEvolutionVerdict,EvolutionRefusal>{
    use delivery_k::evolution::DelSurfaceRow;
    let mut rows=Vec::new();
    let mut v=Vec::new();
    let mut starts=[0;3];
    for (i,m) in [Some(a),Some(b),bridge].into_iter().flatten().enumerate(){
        starts[i]=u32::try_from(rows.len()).unwrap();
        let project=|r:VersionRange,extra:Option<VersionRange>|DelSurfaceRow{
            low:r.min_reader_version,high:r.written_version,has_ops:extra.is_some() as u32,
            op_low:extra.map_or(0,|x|x.min_reader_version),op_high:extra.map_or(0,|x|x.written_version),
            ..Default::default()
        };
        rows.push(project(m.byte_store,m.game_save));
        for (name,e) in &m.collections {
            rows.push(DelSurfaceRow{name:u32::try_from(v.len()).unwrap(),digest:e.shape_digest,
                sourced:e.sourced as u32,..project(e.shape,e.outbox_ops)});
            text(&mut v,name);
        }
    }
    let mut d=[0;4];
    let code=delivery_k::evolution::del_evolution(beta,&rows,&v,starts[1],starts[2],u32::try_from(rows.len()).unwrap(),&mut d).unwrap();
    let surface=||{
        let mut bytes=vec![0;v.len()+32];
        let n=delivery_k::evolution::del_surface(d[0],d[1],&v,&mut bytes).unwrap();
        bytes.truncate(n as usize);
        String::from_utf8(bytes).unwrap()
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
    verdict(true,a,b,None)
}
pub fn check_ga_ota_evolution(bridge:Option<&EvolutionManifest>,a:&EvolutionManifest,b:&EvolutionManifest)->Result<OtaEvolutionVerdict,EvolutionRefusal>{
    verdict(false,a,b,bridge)
}
