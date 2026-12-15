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
            5=>return Err("the executable needs a toolchain directory".into()),
            6=>return Err(format!("Read toolchain manifest: {}; repair the installation",error.unwrap())),
            7=>{
                let e=serde_json::from_slice::<serde_json::Value>(&bytes).unwrap_err();
                return Err(format!("Read toolchain manifest: {e}; refetch the pin"));
            }
            8=>return Err("the core manifest has no browser part pin; refetch the toolchain".into()),
            9=>return Err("the toolchain needs a cache directory".into()),
            10=>return Err("the browser helper is missing; run the pinned bootstrap with open web to fetch its browser part".into()),
            _=>unreachable!()
        };
        op = k::sw_lookup(op, status, cache.is_some()).unwrap();
    }
}
