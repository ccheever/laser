pub fn write_dir_between(
    out:&Path, prepared:Prepared, between:&mut dyn FnMut(&Path),
)->Result<Report,Vec<String>> {
    use std::{fs::{self,File},io::Write,path::PathBuf};
    let Prepared{baked,seeds}=prepared;
    let records=out.join("records");
    let lock_path=out.join(".lock");
    let mut lock=None;
    let mut stream=None;
    let mut part=PathBuf::new();
    let mut file=None;
    let mut entry=PathBuf::new();
    let mut failure=String::new();
    let mut data=Vec::new();
    let mut state=[0u32;13];
    let mut names=[0u8;64];
    for (i,seed) in [Seed::SharedPart,Seed::Unlocked,Seed::LeftoversKept,Seed::CleanupEntryError,Seed::RecordTrusted].into_iter().enumerate(){
        state[10]|=u32::from(seeds.has(seed))<<i;
    }
    state[11]=u32::from(!baked.clips.is_empty());
    state[12]=std::process::id();
    let keys=baked.records.iter().map(|r|r.0).collect::<Vec<_>>();
    let mut status=0;
    let mut payload=Vec::new();
    loop {
        let wanted=baked.records.get(state[2] as usize).map_or(&[][..],|r|&r.1[..]);
        let op=ab_bridge::ab_publish(&mut state,&keys,&mut names,status,&data,wanted).unwrap();
        status=0;
        data.clear();
        let path=out.join(std::str::from_utf8(&names[..state[6] as usize]).unwrap());
        let dir=if state[5]==0 {out}else{&records};
        let mut at=path.as_path();
        let result=match op {
            0=>return Ok(Report{baked,written:state[3] as u64}),
            1=>{at=&records;fs::create_dir_all(&records)}
            2=>{at=&lock_path;File::create(&lock_path).map(|f|lock=Some(f))}
            3=>{
                at=&lock_path;
                match lock.as_ref().unwrap().try_lock(){
                    Ok(())=>Ok(()),
                    Err(fs::TryLockError::WouldBlock)=>{status=3;Ok(())}
                    Err(fs::TryLockError::Error(e))=>Err(e)
                }
            }
            4=>{at=dir;fs::read_dir(dir).map(|r|stream=Some(r))}
            5=>{
                at=dir;
                match stream.as_mut().unwrap().next(){
                    Some(Ok(v))=>{data=v.file_name().to_string_lossy().into_owned().into_bytes();entry=v.path();Ok(())}
                    Some(Err(e))=>Err(e),
                    None=>{stream=None;status=2;Ok(())}
                }
            }
            6=>{at=&entry;fs::remove_file(&entry)}
            7=>{status=if path.exists(){0}else{4};Ok(())}
            8=>fs::read(&path).map(|v|data=v),
            9=>fs::remove_file(&path),
            10=>{
                part=path.clone();
                part.as_mut_os_string().push(std::str::from_utf8(&names[32..32+state[7] as usize]).unwrap());
                File::create(&part).map(|v|file=Some(v))
            }
            11=>{between(&path);Ok(())}
            12=>{
                let src=match state[1] {
                    0=>&baked.records[state[2] as usize].1[..],
                    1=>{payload=exact_game_core::data::encode(&baked.clips);&payload[..]}
                    2=>&baked.catalogue,
                    3=>baked.paths.as_bytes(),
                    4=>&baked.facts,
                    5=>{
                        let rows=baked.memo.0.iter().flat_map(|(&k,m)|[k,m.digest,m.source[0] as u64|((m.source[1] as u64)<<32)]).collect::<Vec<_>>();
                        payload.resize(ab_bridge::ab_memo_bytes(&rows,&mut []).unwrap() as usize,0);
                        ab_bridge::ab_memo_bytes(&rows,&mut payload).unwrap();
                        &payload[..]
                    }
                    6=>{
                        let mut order=vec![0;keys.len()];
                        let clips=state[11]!=0;
                        payload.resize(ab_bridge::ab_runtime(&keys,clips,&mut order,&mut []).unwrap() as usize,0);
                        ab_bridge::ab_runtime(&keys,clips,&mut order,&mut payload).unwrap();
                        &payload[..]
                    }
                    _=>unreachable!(),
                };
                file.as_mut().unwrap().write_all(src)
            }
            13=>{file=None;Ok(())}
            14=>fs::rename(&part,&path),
            15=>{lock=None;Ok(())}
            255=>return Err(vec![match state[9]{
                1=>failure,
                2=>format!("{}: another bake is writing into this directory; bake again once it has finished",lock_path.display()),
                3=>format!("{}: seeded directory entry error",out.display()),
                _=>unreachable!(),
            }]),
            _=>unreachable!(),
        };
        if let Err(e)=result{
            failure=if op==9 {e.to_string()}else{format!("{}: {e}",at.display())};
            status=1;
        }
    }
}
