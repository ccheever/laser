fn evaluate(workspace:&Path, _args:&[String], bytes:&[u8], cuts:&[u32])
        -> (Vec<u32>,Vec<u8>,Vec<u8>) {
    let mut fields=Vec::new();
    loop {
        let n=at_bridge::at_catalogue_arguments(bytes,cuts,&mut fields).unwrap();
        if n<0 { fields.resize((-n).try_into().unwrap(),0); continue; }
        assert!(n>0);
        fields.truncate(n as usize);
        break
    }
    let path=|directory_only| {
        let mut dst=Vec::new();
        loop {
            let n=at_bridge::at_catalogue_archive_path(workspace.as_os_str().as_encoded_bytes(),
                                                      bytes,cuts,directory_only,&mut dst).unwrap();
            if n<0 { dst.resize((-n).try_into().unwrap(),0); continue; }
            assert!(n>0);
            dst.truncate(n as usize);
            return dst;
        }
    };
    (fields,path(true),path(false))
}
