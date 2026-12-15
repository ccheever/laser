fn indexed(s:&str)->Result<(Vec<u32>,[u32;22]),String> {
    let mut slots=[0;22];
    let mut tape=vec![0;s.len()];
    match k::mac_manifest(s.as_bytes(),&mut tape,&mut slots).unwrap(){
        0=>{note("mac_manifest");Ok((tape,slots))},
        2=>Err(serde_json::from_str::<serde_json::Value>(s).err()
               .map_or_else(||"K rejected valid JSON".to_owned(),|e|e.to_string())),
        _=>panic!("short manifest index")
    }
}
pub(crate) fn index(s:&str)->Result<[u32;22],String> { indexed(s).map(|(_,slots)|slots) }

// Only format an error after K has rejected this value. A disagreement
// with serde remains visible to the differential comparison.
fn diagnostic<T: serde::de::DeserializeOwned>(s:&str,pos:u32)->String {
    let value=serde_json::Deserializer::from_str(&s[pos as usize..]).into_iter().next().unwrap();
    match value.and_then(serde_json::from_value::<T>){
        Err(e)=>e.to_string(),Ok(_)=>"K rejected a valid field".into()
    }
}

pub(crate) fn parse(text:&str,slug:&str)->Result<MacosAppConfig,String>{
    use exact_macos::WorkspaceConfig;
    let (tape,p)=indexed(text).map_err(|e|format!("parse app.json: {e}"))?;
    let s=text.as_bytes();
    let mut c=MacosAppConfig::defaults_for(slug);
    let mut buf=vec![0;(2*s.len()+4).max(32)];
    let field=|at:u32,slot:u32,dst:&mut [u8]|{
        let n=k::mac_field(s,at,slot,dst).unwrap();
        assert_ne!(n,-3);
        (n>=0).then(||std::str::from_utf8(&dst[..n as usize]).unwrap().to_owned())
    };
    for (slot,target) in [(0,&mut c.name),(1,&mut c.bundle_id),(2,&mut c.version),
                         (3,&mut c.build_number),(5,&mut c.start_url),(7,&mut c.minimum_os)]{
        if let Some(value)=field(p[slot],slot as u32,&mut buf){*target=value}
    }
    let list=|at:u32,protocol:bool,dst:&mut [u8]|->Option<Vec<String>>{
        let n=k::mac_string_list(s,&tape,at,protocol,dst).unwrap();
        assert_ne!(n,-3);
        let mut bytes=&dst[..usize::try_from(n).ok()?];
        let mut values=Vec::new();
        while !bytes.is_empty(){
            let len=u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
            values.push(std::str::from_utf8(&bytes[4..4+len]).unwrap().to_owned());
            bytes=&bytes[4+len..];
        }
        Some(values)
    };
    c.url_schemes=list(p[4],true,&mut buf).unwrap();
    c.launch=list(p[6],false,&mut buf).ok_or_else(||
        format!("invalid launch: {}",diagnostic::<Vec<String>>(text,p[6])))?;
    let mut nums=[0;8];
    match k::mac_options(s,&p,&mut nums).unwrap(){
        0=>{},
        1=>return Err("host.macos.activationPolicy must be regular or accessory".into()),
        2=>return Err("manifest-accessory-documents: accessory apps cannot use navigate-new".into()),
        3=>return Err("host.macos.workerEngine must be a boolean".into()),
        4=>return Err("host.macos.store must be a boolean".into()),
        _=>panic!("invalid options reply")
    }
    c.accessory=nums[4]!=0;
    c.worker_engine=nums[5]!=0;
    c.store=nums[6]!=0;
    if p[11] as usize!=s.len(){
        c.store_sources=list(p[11],false,&mut buf).ok_or_else(||
            format!("invalid host.macos.storeSources: {}",diagnostic::<Vec<String>>(text,p[11])))?;
        if c.store_sources.is_empty(){return Err("List the native sources or omit host.macos.storeSources".into())}
    }
    if p[12] as usize!=s.len(){
        let mut w=[0;6];
        c.workspace=Some((||{
            if !k::mac_workspace_slots(s,&tape,p[12],&mut w).unwrap(){return None}
            Some(WorkspaceConfig{
                panes:list(w[0],false,&mut buf)?,dividers:list(w[1],false,&mut buf)?,
                rows:field(w[2],22,&mut buf)?,
                unsaved_indicator:match s.get(w[3] as usize){
                    None|Some(b'n')=>None,_=>Some(field(w[3],22,&mut buf)?)
                },
                document_field:field(w[4],22,&mut buf)?,document_title:field(w[5],22,&mut buf)?,
            })
        })().ok_or_else(||format!("invalid host.macos.workspace: {}",diagnostic::<WorkspaceConfig>(text,p[12])))?);
    }
    if nums[7]==2{return Err("host.macos.window.keepRunning must be true or false".into())}
    c.window.width=f64::from_bits(nums[0]);
    c.window.height=f64::from_bits(nums[1]);
    c.window.min_width=f64::from_bits(nums[2]);
    c.window.min_height=f64::from_bits(nums[3]);
    c.window.keep_running=nums[7]!=0;
    note("mac_options");
    c.validate()?;
    Ok(c)
}
