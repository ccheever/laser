type Approvals=(Vec<String>,BTreeMap<String,String>,BTreeSet<String>);
type ResolvedUnit=(ModuleSchema,BTreeMap<String,BTreeMap<String,Value>>,BTreeMap<String,String>,Option<String>,Option<Approvals>);

fn implementation(app:&Path,id:&str,target:Target,files:&[PathBuf])->Result<String,String> {
    let app=app.to_str().ok_or("module path is not UTF-8")?;
    let names=files.iter().map(|v|v.to_str().ok_or("module path is not UTF-8")).collect::<Result<Vec<_>,_>>()?;
    let mut log:Vec<(String,bool,String)>=vec![];
    loop {
        match manifest_call(k::ms_implementation,&(app,id,target,&names,&log).ms_bytes()){
            Err(req) if req.starts_with("mac:")||req.starts_with("file:")=>{
                let (op,path)=req.split_once(':').unwrap();
                let file=Path::new(path);
                let link=op=="mac" && file.is_symlink();
                let bytes=if link {mac_framework_alias(file)?.as_os_str().as_encoded_bytes().to_vec()}
                    else {fs::read(file).map_err(|e|format!("{path}: {e}"))?};
                log.push((path.into(),link,crate::digest::sha256_hex(&bytes)));
            }
            result=>return result
        }
    }
}

fn swift_pins(app:&Path)->Result<BTreeMap<String,String>,String>{
    let path=child(&app.join("modules"),"Package.resolved")?;
    let bytes=fs::read(&path).map_err(|e|e.to_string())?;
    let reply=k::call(|s,dst|{
        let mut work=vec![0;dst.len()];
        let mut tape=vec![0;dst.len()];
        k::ms_swift_pins(s,&mut work,&mut tape,dst)
    },&(path.to_str().ok_or("module path is not UTF-8")?,k::rows::Raw(&bytes)).ms_bytes())?;
    Ok(k::fields(&reply).chunks_exact(2).map(|pair|(pair[0].clone(),pair[1].clone())).collect())
}

fn release_bytes(app:&Path,target:Target,artifact:&str,packages:&[&str])->Result<String,String>{
    let app=app.canonicalize().map_err(|e|e.to_string())?;
    let routes=protocol_routes(&app)?;
    let mut units:Vec<ResolvedUnit>=vec![];
    let mut files=vec![];
    let mut pins=None;
    loop {
        let answer=manifest_call(k::ms_release_for,&(target,artifact,packages,&routes,(&units,&pins)).ms_bytes());
        match answer {
            Err(r) if r.starts_with("unit:")=>{
                let (unit,paths)=Workspace::read_inputs(&app,&r[5..],&[target])?;
                files=paths;
                units.push((unit.schema,unit.defaults,unit.origins,None,None));
            }
            Err(r) if r.starts_with("hash:")=>{
                units.last_mut().unwrap().3=Some(implementation(&app,&r[5..],target,&files)?);
            }
            Err(r) if r.starts_with("access:")=>{
                let unit=units.last_mut().unwrap();
                let a=apple_access(&app,&r[7..],target,&unit.0.slices[0].grants)?;
                unit.4=Some((a.names,a.purposes,a.schemes));
            }
            Err(r) if r.starts_with("pins:")=>{
                pins=Some(if app.join(&r[5..]).exists(){swift_pins(&app)?}else{BTreeMap::new()});
            }
            result=>return result
        }
    }
}
pub(super) fn release_for(app:&Path,target:Target,artifact:&str,packages:&[&str])->Result<Release,String>{
    Ok(serde_json::from_str(&release_bytes(app,target,artifact,packages)?).expect("K Release ABI"))
}
fn inspect_bytes(app:&Path,plan:&exact_plan::Plan,target:Target,optional:bool)->Result<Option<String>,String>{
    let groups=(plan.modules.iter().map(|m|(plan.str(m.extension),plan.str(m.package))).collect::<Vec<_>>(),
        plan.views.iter().map(|m|(plan.str(m.extension),plan.str(m.package))).collect::<Vec<_>>(),
        plan.module_events.iter().map(|m|(plan.str(m.extension),plan.str(m.package))).collect::<Vec<_>>());
    let run=|raw:Option<&[u8]>|manifest_call(if optional{k::ms_release}else{k::ms_inspect},&(&groups,raw.map(k::rows::Raw)).ms_bytes());
    let result=match run(None) {
        Err(v) if v=="read:app.json"=>run(Some(&manifest_completion(app)?)),
        other=>other
    }?;
    if result.is_empty(){return Ok(None)}
    let parts=k::fields(&result);
    let packages=parts[1..].iter().map(String::as_str).collect::<Vec<_>>();
    release_bytes(app,target,&parts[0],&packages).map(Some)
}
pub fn release(app:&Path,plan:&exact_plan::Plan,target:Target)->Result<Option<Vec<u8>>,String>{
    inspect_bytes(app,plan,target,true)?.map(|record|k::call(k::ms_release_json,record.as_bytes()).map(String::into_bytes)).transpose()
}
pub fn inspect(app:&Path,plan:&exact_plan::Plan,target:Target)->Result<Release,String>{
    Ok(serde_json::from_str(&inspect_bytes(app,plan,target,false)?.unwrap()).expect("K Release ABI"))
}
