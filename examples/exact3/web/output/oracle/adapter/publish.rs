    fn io_error(op:u32,name:&str,error:impl ToString)->Diagnostic{
        let detail=error.to_string();
        let render=|help|text(|dst|k::web_output_error(op,help,name.as_bytes(),detail.as_bytes(),dst));
        refusal(IO,render(false),render(true))
    }
    let mut assets:Vec<_>=assets.values_mut().collect();
    let (paths,ends)=pack(assets.iter().map(|v|v.published_path.as_str()));
    let flat=k::file_map::flat(&files);
    let capacity=files.len()+assets.len();
    let mut rows=vec![0;capacity*6];
    let mut flags=vec![0;capacity];
    let mut stored=vec![0;flat.len()+paths.len()+8*ends.len()];
    let n=k::web_output_publication(&flat,&paths,&ends,&mut rows,&mut flags,&mut stored).unwrap();
    flags.truncate(usize::try_from(n).unwrap());
    #[cfg(test)]
    {
        // Independent check of the handles against the original index.
        let (keys,limits)=pack(files.keys().chain(assets.iter().map(|a|&a.published_path)).map(String::as_str));
        let mut labels=vec![0;capacity*2];
        let mut kinds=vec![0;capacity];
        let count=k::web_output_inventory(&keys,&limits,files.len().try_into().unwrap(),&mut labels,&mut kinds).unwrap();
        assert_eq!(count,n);
        assert_eq!(flags,kinds[..flags.len()]);
        for i in 0..flags.len(){assert_eq!(labels[2*i..2*i+2],rows[6*i..6*i+2]);}
    }
    drop(files);
    drop(flat);
    let span=|i:usize|&stored[rows[i] as usize..rows[i+1] as usize];
    let names:Vec<_>=(0..flags.len()).map(|i|std::str::from_utf8(span(6*i+2)).unwrap()).collect();
    collisions(names.clone(),0,true)?;
    let parent=out.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let raw_only=measure==Measure::RawOnly;
    let recorded=receipt.is_some();
    let mut receipt=receipt;
    let mut stage=None;
    let mut staged_receipt=None;
    let mut revisions=vec![String::new();names.len()];
    let mut compressed=Vec::new();
    let mut distinct=0;
    let mut compression_bytes=0;
    let mut artifacts=Vec::new();
    let mut lengths=Vec::with_capacity(names.len());
    let mut encoded=Vec::with_capacity(names.len());
    let mut job=[0u64;8];
    let mut reply=Vec::new();
    let mut result_value=None;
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
                    return Err(io_error(1,"","").into());
                }
                2=>std::fs::create_dir_all(parent).map_err(|e|io_error(op as u32,"",e))?,
                3=>stage=Some(tempfile::Builder::new().prefix(".exact-site-").tempdir_in(parent)
                    .map_err(|e|io_error(op as u32,"",e))?),
                4=>{
                    let mut blobs=Vec::new();
                    for i in 0..names.len() {
                        let (file,asset)=(rows[6*i],rows[6*i+1]);
                        let data=span(6*i+4);
                        let digest=assets.get(asset.wrapping_sub(1) as usize).map_or(&[][..],|a|a.digest.as_bytes());
                        let revision=text(|dst|k::web_output_digest(file,asset,data,digest,dst));
                        if file!=0 {
                            #[cfg(test)]
                            if asset==0 {assert_eq!(revision,text(|dst|k::web_output_revision(data,dst)))}
                            blobs.push((revision.clone(),data));
                        }
                        revisions[i]=revision;
                    }
                    (compressed,distinct,compression_bytes)=crate::output_measure::schedule(&blobs,measure)?;
                }
                5..=10=>{
                    let i=job[3] as usize;
                    let name=names[i];
                    let (file,asset)=(rows[6*i],rows[6*i+1]);
                    let path=stage.as_ref().unwrap().path().join(name);
                    let published=out.join(name);
                    let refused=|e|io_error(op as u32,name,e);
                    match op {
                        5=>std::fs::create_dir_all(path.parent().unwrap()).map_err(|e|io_error(op as u32,"",e))?,
                        6=>{
                            let data=span(6*i+4);
                            OpenOptions::new().write(true).create_new(true).open(&path)
                                .and_then(|mut f|f.write_all(data)).map_err(refused)?;
                            raw=data.len() as u64;
                            brotli=(!raw_only).then(||compressed[file as usize-1] as usize);
                        }
                        7=>{
                            (raw,brotli)=assets[asset as usize-1].reuse(&path).map_err(refused)?;
                            cached=brotli.is_some();
                            if raw_only {brotli=None}
                        }
                        8=>brotli=Some(brotli_bytes(&std::fs::read(&path).map_err(refused)?)?),
                        9=>assets[asset as usize-1].installed(&path,published,brotli).map_err(refused)?,
                        10=>{
                            let revision=std::mem::take(&mut revisions[i]);
                            artifacts.push(Artifact{path:published.to_string_lossy().into_owned(),revision,bytes:raw});
                            lengths.push(raw);
                            encoded.push(brotli.unwrap_or_default() as u64);
                        }
                        _=>unreachable!()
                    }
                }
                11=>staged_receipt=Some(receipt.take().unwrap().stage(out,stage.as_ref().unwrap().path())?),
                12=>{
                    let (keys,ends)=pack(names.iter().copied());
                    let wire=bytes(|dst|k::web_output_result(&keys,&ends,&lengths,&encoded,measure as u32,
                        cfg!(test),distinct,compression_bytes,dst));
                    result_value=Some(serde_json::from_slice(&wire).expect("K publication result"));
                    let dir=stage.as_mut().unwrap();
                    std::fs::rename(dir.path(),out).map_err(|e|io_error(op as u32,"",e))?;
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
    let mut outcome=Outcome::new(result_value.expect("completed output"),
        text(|dst|k::web_output_summary(job[5],dst)));
    outcome.artifacts=artifacts;
    Ok(outcome)
}
