pub(crate) struct BlockingEnvironment(Vec<u8>);

impl BlockingEnvironment {
    pub(crate) fn resolve(root:&Path,deadline:Option<Instant>) -> Result<Self,String> {
        use std::os::unix::ffi::OsStrExt;
        fn tool(kind:u32,value:&str)->String {
            let mut dst=vec![0;value.len()+96];
            let n=k::ffi::lo_process_tool(kind,value.as_bytes(),&mut dst).unwrap();
            dst.truncate(n as usize);
            String::from_utf8(dst).unwrap()
        }
        let mut request=0;
        let wire=loop {
            let file=tool(request,"");
            let raw=crate::units::read(root,&file)?;
            let is_toml=match k::ffi::lo_process_pin_file(request,raw.is_some()).unwrap() {
                1=>{request=1;continue;}
                2=>break tool(2,""),
                3=>true,
                4=>false,
                _=>unreachable!(),
            };
            let raw=raw.unwrap();
            let mut text=vec![0;raw.len()];
            let mut events=vec![0;(raw.len()+2)*16];
            let mut result=vec![0;raw.len()];
            let n=k::ffi::lo_process_channel(raw.as_bytes(),is_toml,&mut events,&mut text,&mut result).unwrap();
            if n<0 {
                let mut dst=vec![0;raw.len()*4+512];
                let len=k::ffi::lo_process_config_error((-n) as u64,file.as_bytes(),raw.as_bytes(),&events,&mut dst).unwrap();
                dst.truncate(len as usize);
                return Err(String::from_utf8(dst).unwrap());
            }
            break tool(3,std::str::from_utf8(&result[..n as usize]).unwrap());
        };
        let args=wire.splitn(5,'\0').collect::<Vec<_>>();
        let cargo=capture(root,&args,&[],deadline).map_err(|e|tool(4,&e))?;
        let span=k::ffi::lo_process_tool(5,cargo.as_bytes(),&mut []).unwrap();
        let executable=&cargo[(span>>32) as usize..][..span as u32 as usize];
        let inherited=std::env::var_os("PATH").unwrap_or_default();
        let mut bytes=vec![0;2*cargo.len()+inherited.len()+1];
        let word=k::ffi::lo_process_resolve(cargo.as_bytes(),inherited.as_bytes(),
            Path::new(executable).is_file(),&mut bytes).unwrap();
        let mut env=vec![0;bytes.len()+96];
        let n=k::ffi::lo_process_environment(word,&bytes,&mut env).unwrap();
        env.truncate(n.unsigned_abs() as usize);
        if n<0 {return Err(String::from_utf8(env).unwrap());}
        Ok(Self(env))
    }

    fn apply(&self, command:&mut Command) {
        use std::os::unix::ffi::OsStrExt;
        for binding in self.0.split(|&b|b==0) {
            let mut pair=binding.splitn(2,|&b|b==b'=').map(std::ffi::OsStr::from_bytes);
            let name=pair.next().unwrap();
            if let Some(value)=pair.next() {command.env(name,value);}
            else {command.env_remove(name);}
        }
        for (name,_) in std::env::vars_os() {
            if k::ffi::lo_process_scrubbed(name.as_bytes()).unwrap() {command.env_remove(name);}
        }
    }
