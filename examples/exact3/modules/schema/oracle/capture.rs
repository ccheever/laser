
type CaptureAccess=(Vec<String>,BTreeMap<String,String>,BTreeSet<String>);
type CaptureNode=(ModuleSchema,BTreeMap<String,BTreeMap<String,Value>>,BTreeMap<String,String>,Option<String>,Option<CaptureAccess>);

pub(crate) fn capture(app:&Path,target:Target,artifact:&str,packages:&[&str])->Result<Release,String>{
    let result=release_for(app,target,artifact,packages);
    let _=capture_parts(app,target,artifact,packages,&result);
    result
}
fn capture_parts(app:&Path,target:Target,artifact:&str,packages:&[&str],result:&Result<Release,String>)->Result<(),String>{
    let app=app.canonicalize().unwrap();
    let routes=protocol_routes(&app)?;
    let mut units:Vec<CaptureNode>=vec![];
    let mut pins:Option<BTreeMap<String,String>>=None;
    let encode=|nodes:&[CaptureNode],pins:&Option<BTreeMap<String,String>>|(target,artifact,packages,&routes,(nodes,pins)).ms_bytes();
    let mut sdk=false;
    for &id in packages{
        crate::capture_vector("release_for",encode(&units,&pins),Err(format!("unit:{id}")));
        let (unit,files)=Workspace::read_inputs(&app,id,&[target])?;
        let prefix=app.join("modules").join(slug(id)?).join(target.as_str());
        let has_sdk=target.is_apple()&&files.iter().any(|p|p.starts_with(prefix.join("SDK")));
        sdk|=has_sdk;
        let names=files.iter().map(|p|format!("/app/{}",p.strip_prefix(&app).unwrap().display())).collect::<Vec<_>>();
        let mut log:Vec<(String,bool,String)>=vec![];
        for (p,name) in files.iter().zip(&names) {
            if !p.starts_with(&prefix){continue;}
            if log.is_empty(){
                let op=if target==Target::Macos{"mac"}else{"file"};
                crate::capture_vector("implementation",("/app",id,target,&names,&log).ms_bytes(),Err(format!("{op}:{name}")));
            }
            let link=target==Target::Macos && p.is_symlink();
            let bytes=if link{mac_framework_alias(p)?.as_os_str().as_encoded_bytes().to_vec()}else{fs::read(p).unwrap()};
            log.push((name.clone(),link,crate::digest::sha256_hex(&bytes)));
        }
        let digest=format!("{}{}",has_sdk as u8,implementation(&app,id,target,files)?);
        crate::capture_vector("implementation",("/app",id,target,&names,&log).ms_bytes(),Ok(digest.clone()));
        units.push((unit.schema,unit.defaults,unit.origins,None,None));
        crate::capture_vector("release_for",encode(&units,&pins),Err(format!("hash:{id}")));
        units.last_mut().unwrap().3=Some(digest);
        let grants=&units.last().unwrap().0.slices[0].grants;
        if target.is_apple()&&!grants.is_empty(){
            crate::capture_vector("release_for",encode(&units,&pins),Err(format!("access:{id}")));
            let a=apple_access(&app,id,target,grants)?;
            units.last_mut().unwrap().4=Some((a.names,a.purposes,a.schemes));
        }
    }
    if sdk{
        crate::capture_vector("release_for",encode(&units,&pins),Err("pins:modules/Package.resolved".into()));
        pins=Some(if app.join("modules/Package.resolved").exists(){swift_pins(&app)?}else{BTreeMap::new()});
    }
    let response=result.as_ref().map(|v|serde_json::to_string(v).unwrap()).map_err(|v|v.clone());
    crate::capture_vector("release_for",encode(&units,&pins),response.clone());
    if let Ok(raw)=response {
        crate::capture_vector("release_json",raw.into_bytes(),Ok(serde_json::to_string_pretty(result.as_ref().unwrap()).unwrap()));
    }
    Ok(())
}
pub(crate) fn pin_cases(){
    let app=std::env::temp_dir().join("swift-cases");
    fs::create_dir_all(app.join("modules")).unwrap();
    for raw in [r#"{"pins":[{"identity":"vendor","state":{"revision":"abc"}},{"identity":"other","state":{"revision":"x"}}]}"#,
        r#"{"pins":[{"identity":"vendor","state":{"revision":"abc"}}]}"#,
        r#"{"pins":[{"identity":"vendor","state":{"revision":"xyz"}}]}"#,
        r#"{"version":2,"pins":[{"state":{"version":"1.2.3","revision":"abc"},"identity":"NÉW"}]}"#,
        r#"{"pins":[{"identity":"X"},{"identity":"x"}]}"#,r#"{"pins":[]}"#,r#"{"pins":[{}]}"#,"{}","{"]{
        fs::write(app.join("modules/Package.resolved"),raw).unwrap();
        let expected=swift_pins(&app).map(|r|{
            let v:Value=serde_json::from_str(raw).unwrap();
            crate::fields(v["pins"].as_array().unwrap().iter().flat_map(|p|{
                let key=p["identity"].as_str().unwrap().to_lowercase();
                [key.clone(),r[&key].clone()]
            }))
        });
        let lock=app.join("modules/Package.resolved");
        crate::capture_vector("swift_pins",(lock.to_str().unwrap(),crate::rows::Raw(raw.as_bytes())).ms_bytes(),expected);
    }
    fs::remove_dir_all(app).unwrap();
}
