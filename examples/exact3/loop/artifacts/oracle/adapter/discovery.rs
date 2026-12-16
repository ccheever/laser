fn resolve(
    root: &Path,
    tracked: &str,
    manifest: &str,
    deadline: Option<Instant>,
    environment: Option<&process::BlockingEnvironment>,
) -> Result<Option<PathBuf>, String> {
    use std::os::unix::ffi::OsStrExt;
    let base = root.as_os_str().as_bytes();
    let mut input=Vec::new();
    input.extend_from_slice(&(base.len() as u64).to_le_bytes());
    input.extend_from_slice(&(manifest.len() as u64).to_le_bytes());
    input.extend_from_slice(base);
    input.extend_from_slice(manifest.as_bytes());
    input.extend_from_slice(tracked.as_bytes());
    let mut state=[0;20];
    let mut bytes=vec![0;manifest.len().saturating_mul(2).saturating_add(64).min(u32::MAX as usize)];
    let mut reply=[0;6];
    let mut action=0;
    let mut stat_error=String::new();
    let mut cargo_error=String::new();
    loop {
        let op=super::art_abi::lo_artifacts_step(action,3,&input,&mut state,&mut bytes,&reply).unwrap();
        let start=state[7] as usize;
        let dest=state[9] as usize;
        let arg=&bytes[start..start+state[8] as usize];
        reply=[state[1],0,0,state[2],state[3],0];
        let payload = match op {
            0 => {
                let result=||String::from_utf8(bytes[dest..dest+state[12] as usize].to_vec()).unwrap();
                return match (state[11],state[15]) {
                    (0,0)=>Ok(Some(PathBuf::from(result()))),
                    (0,1)=>Ok(None),
                    (1,2)=>Err(cargo_error),
                    (1,3)=>Err(format!("resolve tracked manifest {manifest}: {stat_error}")),
                    (1,4)=>Err("cargo locate-project returned no workspace root".into()),
                    (1,5)=>{
                        let doc=&bytes[dest..dest+state[12] as usize];
                        let failure=super::art_abi::lo_artifacts_metadata(doc,&[],&[],false,&mut vec![0;doc.len()]).unwrap();
                        Err(super::artifact_json_error(doc,failure))
                    },
                    _=>Err(format!("workspace resolution refused: {}",state[15])),
                }
            }
            6 => {
                let requested=Path::new(std::ffi::OsStr::from_bytes(arg));
                match root.join(requested).canonicalize() {
                    Ok(path)=>{
                        reply[1]=path.is_file() as u64;
                        path.as_os_str().as_bytes().to_vec()
                    }
                    Err(e)=>{
                        reply[2]=1;
                        stat_error=e.to_string();
                        Vec::new()
                    }
                }
            }
            12 => {
                let args=std::str::from_utf8(arg).unwrap().split('\0').collect::<Vec<_>>();
                match process::capture_blocking(root,&args,deadline,environment) {
                    Ok(s)=>s.into_bytes(),
                    Err(e)=>{
                        reply[2]=1;
                        cargo_error=e;
                        Vec::new()
                    }
                }
            }
            _=>unreachable!()
        };
        let needed=(dest+payload.len()).saturating_mul(2).min(u32::MAX as usize);
        if needed>bytes.len(){
            bytes.resize(needed,0);
            assert!(super::art_abi::lo_artifacts_extend(&mut state,needed as u32).unwrap());
        }
        bytes[dest..dest+payload.len()].copy_from_slice(&payload);
        reply[5]=payload.len() as u64;
        action=1;
    }
}
