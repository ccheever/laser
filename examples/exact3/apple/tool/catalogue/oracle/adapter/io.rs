fn store_io(kind:u32,path:&Path,target:&Path)->io::Result<Option<File>> {
    let mut state=[0u64;17];
    state[0]=1;
    let mut done=Vec::new();
    let mut held:Option<File>=None;
    let mut failure=None;
    loop {
        assert_eq!(at_bridge::at_store_io(kind,cfg!(target_os="macos"),&done,&mut state).unwrap(),0);
        let (op,handle,arg,flags)=(state[11],state[12],state[13],state[16]);
        if op==0 {
            if state[4]!=0 {return Err(failure.unwrap());}
            assert_eq!(state[7],held.is_some() as u64);
            return Ok(held);
        }
        done=state[9..13].to_vec();
        let mut data=0;
        let result:io::Result<()>=match op {
            2=>{
                assert_eq!(handle,1);
                OpenOptions::new().create(flags&1!=0).truncate(flags&4!=0).write(flags&2!=0)
                    .open(path).map(|f|{held=Some(f);data=7;})
            }
            14=>{
                assert_eq!((handle,flags),(7,2));
                held.as_ref().unwrap().lock()
            }
            3=>{assert_eq!(handle,7);drop(held.take().unwrap());Ok(())}
            30=>{assert_eq!(handle,1);fs::remove_dir_all(path)}
            10=>{assert_eq!((handle,arg),(1,2));fs::rename(path,target)}
            #[cfg(target_os="macos")]
            28=>{
                assert_eq!((handle,arg),(1,2));
                (||->io::Result<()>{
                    use std::ffi::CString;
                    let a=CString::new(path.as_os_str().as_encoded_bytes()).map_err(|e|{data=1;e})?;
                    let b=CString::new(target.as_os_str().as_encoded_bytes()).map_err(|e|{data=1;e})?;
                    if unsafe {libc::clonefile(a.as_ptr(),b.as_ptr(),0)}==0 {Ok(())}
                    else {Err(io::Error::last_os_error())}
                })()
            }
            29=>{assert_eq!((handle,arg),(1,2));fs::copy(path,target).map(drop)}
            _=>unreachable!(),
        };
        match result {
            Ok(())=>done.extend([0,0,data,0]),
            Err(e)=>{
                let code=e.raw_os_error().unwrap_or(-1) as i64 as u64;
                done.extend([u64::MAX,code,data,0]);
                failure=Some(e);
            }
        }
    }
}

pub(super) fn lock(path:&Path)->io::Result<File> {
    store_io(0,path,Path::new("")).map(Option::unwrap)
}

pub(super) fn remove_if_present(path:&Path)->io::Result<()> {
    store_io(1,path,Path::new("")).map(drop)
}

pub(super) fn transfer(source:&Path,destination:&Path)->io::Result<()> {
    store_io(2,source,destination).map(drop)
}

fn rename_store(source:&Path,destination:&Path)->io::Result<()> {
    store_io(3,source,destination).map(drop)
}
