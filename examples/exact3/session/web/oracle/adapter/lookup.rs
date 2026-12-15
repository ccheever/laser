fn helper_at(executable: &Path, checkout: &Path) -> Result<PathBuf, String> {
    let root = executable.parent().and_then(Path::parent);
    let cache = root.and_then(Path::parent);
    let mut op = k::sw_lookup(0, 0, root.is_some()).unwrap();
    let mut path = PathBuf::new();
    let mut pin = [0; 64];
    let mut bytes = Vec::new();
    let mut error = None;
    loop {
        let status=match op {
            1=>match std::fs::read(root.unwrap().join("manifest.json")){
                Ok(data)=>{bytes=data;k::sw_manifest(&bytes,&mut pin).unwrap()}
                Err(e) if e.kind()==std::io::ErrorKind::NotFound=>3,
                Err(e)=>{error=Some(e);4}
            },
            2=>{path=checkout.join("helper.mjs");u32::from(!path.is_file())}
            3=>{path=cache.unwrap().join(std::str::from_utf8(&pin).unwrap()).join("session/web/helper.mjs");u32::from(!path.is_file())}
            4=>return Ok(path),
            5..=10=>{
                let detail=match op {
                    6=>error.unwrap().to_string(),
                    7=>serde_json::from_slice::<serde_json::Value>(&bytes).unwrap_err().to_string(),
                    _=>String::new(),
                };
                let mut dst=vec![0;128+detail.len()];
                let n=k::sw_lookup_reason(op,detail.as_bytes(),&mut dst).unwrap();
                assert!(n>0);
                dst.truncate(n as usize);
                return Err(String::from_utf8(dst).unwrap());
            }
            _=>unreachable!()
        };
        op = k::sw_lookup(op, status, cache.is_some()).unwrap();
    }
}
