    fn artifact_inputs(&self)->(Vec<u8>,[u64;19]) {
        use std::os::unix::ffi::OsStrExt;
        let mut text=Vec::new();
        let mut span=|s:&[u8]|{
            let offset=u32::try_from(text.len()).unwrap();
            text.extend_from_slice(s);
            (u64::from(offset)<<32)|u64::from(u32::try_from(s.len()).unwrap())
        };
        let words=[
            span(self.directory.path().as_os_str().as_bytes()),span(self.path.as_bytes()),
            self.declared as u64,self.test_threads as u64,span(self.root.as_os_str().as_bytes()),
            self.target.as_deref().map_or(u64::MAX,|p|span(p.as_os_str().as_bytes())),
            self.inherited_target.as_deref().map_or(u64::MAX,|p|span(p.as_bytes())),
            self.tools.as_deref().map_or(u64::MAX,|p|span(p.as_bytes())),
            self.shared_build_directory as u64,self.native_cache as u64,
            self.device_recipe as u64,self.carrier_cache as u64,
            span(&artifact_frame(&self.prebuilt.iter().map(String::as_str).collect::<Vec<_>>())),
            self.publishes.as_deref().map_or(u64::MAX,|p|span(p.as_bytes())),
            span(&artifact_frame(&self.shared_products.iter().map(String::as_str).collect::<Vec<_>>())),
            self.simulator as u64,
            self.simctl_trace.as_deref().map_or(u64::MAX,|p|span(p.as_os_str().as_bytes())),
            self.reaped as u64,u64::MAX
        ];
        (text,words)
    }
    fn environment(&self, command:&mut Command) {
        use std::os::unix::ffi::OsStrExt;
        use std::ffi::OsStr;
        let (text,words)=self.artifact_inputs();
        let groups=std::env::var_os(crate::process::HOURLY_CHILD_GROUPS).is_some();
        let private=std::env::var_os("EXACT_HOURLY_PRIVATE_TARGET").is_some();
        let mut n=1024;
        loop {
            let mut dst=vec![0;n];
            let used=art_abi::lo_artifacts_environment(&text,&words,groups,private,&mut dst).unwrap();
            if used==u32::MAX {n=evidence::grow(n);continue}
            assert_ne!(used,u32::MAX-1);
            let mut bytes=&dst[..used as usize];
            while !bytes.is_empty(){
                let size=u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
                let key=OsStr::from_bytes(&bytes[4..4+size]);
                bytes=&bytes[4+size..];
                let len=u32::from_le_bytes(bytes[..4].try_into().unwrap());
                bytes=&bytes[4..];
                if len==u32::MAX {command.env_remove(key);}
                else {
                    command.env(key,OsStr::from_bytes(&bytes[..len as usize]));
                    bytes=&bytes[len as usize..];
                }
            }
            return
        }
    }
