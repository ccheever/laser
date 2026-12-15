    let mut assets:BTreeMap<_,_>=assets.values_mut().map(|v|(v.published_path.clone(),v)).collect();
    let names:Vec<_>=files.keys().chain(assets.keys()).cloned().collect::<BTreeSet<_>>().into_iter().collect();
    collisions(names.iter().map(String::as_str).collect(),0,true)?;
    let flags:Vec<u8>=names.iter().map(|n|files.contains_key(n) as u8+2*assets.contains_key(n) as u8).collect();
    let parent=out.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let raw_only=measure==Measure::RawOnly;
    let recorded=receipt.is_some();
    let mut receipt=receipt;
    let mut stage=None;
    let mut staged_receipt=None;
    let mut revisions=BTreeMap::new();
    let mut compressed=BTreeMap::new();
    let mut compression_bytes=0;
    let mut artifacts=Vec::new();
    let mut measured=Vec::new();
    let mut job=[0u64;8];
    let mut reply=Vec::new();
    let mut error=None;
    let mut raw=0;
    let mut brotli=None;
    loop {
        match k::web_output_write(1,&flags,recorded,raw_only,false,&reply,&mut job).unwrap(){
            0=>break,
            3=>(),
            5=>return Err(error.unwrap()),
            status=>panic!("bad publication completion {status}"),
        }
        let op=job[2];
        let mut cached=false;
        let result=(||->Result<(),Box<Diagnostic>>{
            match op {
                1=>if out.exists() {
                    return Err(refusal(IO,"Output already exists; a build cannot erase unrelated files","Choose a new output destination").into());
                }
                2=>std::fs::create_dir_all(parent).map_err(|e|refusal(IO,format!("Cannot create output parent: {e}"),"Choose a writable output parent directory"))?,
                3=>stage=Some(tempfile::Builder::new().prefix(".exact-site-").tempdir_in(parent)
                    .map_err(|e|refusal(IO,format!("Cannot create staging directory: {e}"),"Choose a writable output parent"))?),
                4=>{
                    let mut blobs=Vec::new();
                    for (name,data) in &files {
                        let revision=assets.get(name).map_or_else(
                            ||text(|dst|k::web_output_revision(data,dst)),|v|v.digest.clone());
                        blobs.push((revision.clone(),data.as_slice()));
                        revisions.insert(name,revision);
                    }
                    (compressed,compression_bytes)=crate::output_measure::schedule(blobs,measure)?;
                }
                5..=10=>{
                    let name=&names[job[3] as usize];
                    let path=stage.as_ref().unwrap().path().join(name);
                    let published=out.join(name);
                    let refused=|e|refusal(IO,format!("Cannot write artifact {name}: {e}"),"Restore output write access and free disk space, then retry");
                    match op {
                        5=>std::fs::create_dir_all(path.parent().unwrap()).map_err(|e|refusal(IO,format!("Cannot create artifact directory: {e}"),"Restore write access to the output parent and retry"))?,
                        6=>{
                            let data=&files[name];
                            OpenOptions::new().write(true).create_new(true).open(&path)
                                .and_then(|mut f|f.write_all(data)).map_err(refused)?;
                            raw=data.len() as u64;
                            brotli=compressed.get(&revisions[name]).copied();
                        }
                        7=>{
                            (raw,brotli)=assets[name].reuse(&path).map_err(refused)?;
                            cached=brotli.is_some();
                            if raw_only {brotli=None}
                        }
                        8=>brotli=Some(brotli_bytes(&std::fs::read(&path).map_err(refused)?)?),
                        9=>assets.get_mut(name).unwrap().installed(&path,published,brotli).map_err(refused)?,
                        10=>{
                            let revision=revisions.remove(name).unwrap_or_else(||assets[name].digest.clone());
                            artifacts.push(Artifact{path:published.to_string_lossy().into_owned(),revision,bytes:raw});
                            measured.push(match brotli{
                                Some(b)=>json!({"file":name,"raw":raw,"brotli":b}),
                                None=>json!({"file":name,"raw":raw})
                            });
                        }
                        _=>unreachable!()
                    }
                }
                11=>staged_receipt=Some(receipt.take().unwrap().stage(out,stage.as_ref().unwrap().path())?),
                12=>{
                    let dir=stage.as_mut().unwrap();
                    std::fs::rename(dir.path(),out).map_err(|e|refusal(IO,format!("Cannot publish staging directory: {e}"),"Choose a new output destination in a writable parent and retry"))?;
                    dir.disable_cleanup(true);
                    if let Some(r)=&mut staged_receipt {r.disable_cleanup(true)}
                }
                13=>drop(staged_receipt.take()),
                14=>drop(stage.take()),
                _=>unreachable!(),
            }
            Ok(())
        })();
        reply=vec![job[0],job[1],job[7],result.is_err() as u64,1,cached as u64];
        if let Err(e)=result{error=Some(e)}
    }
    let _=compression_bytes;
    let mut outcome=Outcome::new(json!({"files":measured}),format!("Built {} files",job[5]));
    outcome.artifacts=artifacts;
    #[cfg(test)]
    {outcome.result["compression_work"]=json!({"artifacts":compressed.len(),"bytes":compression_bytes});}
    Ok(outcome)
}
