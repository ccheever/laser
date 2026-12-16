pub(super) fn interfaces(out:&Path,api:&Path)->Result<(),String>{
    use std::io::{Read,Write};
    use std::fs::{self,File};
    let mut file=None::<File>;
    let mut body=Vec::<u8>::new();
    let mut data=Vec::with_capacity(32768);
    let mut arg=vec![0;128];
    let mut req=[0u64;16];
    req[0]=1;
    loop {
        let mut next=req;
        let n=ffi::at_packages_interfaces(1,&data,&mut next,&mut arg).map_err(|e|format!("{e:?}"))?;
        if n<0 {
            arg.resize(u32::try_from(-n).map_err(|_|"invalid interface request")? as usize,0);
            continue;
        }
        req=next;
        match req[4]{
            4=>body.extend_from_slice(&data),
            5=>body.clear(),
            _=>{}
        }
        data.clear();
        let name=std::str::from_utf8(&arg[..n as usize]).map_err(|e|e.to_string())?;
        let offset=req[5] as usize;
        let count=req[6] as usize;
        let result:io::Result<u64>=match req[2] {
            0=>return if req[7]==0 {Ok(())} else {Err(name.to_owned())},
            6=>fs::create_dir_all(out.join(name)).map(|_|0),
            2=>{
                let f=match req[7] {
                    0=>File::open(out.join(name)),
                    1=>File::open(api.join(name)),
                    2=>File::create(api.join(name)),
                    _=>return Err("invalid open request".into()),
                };
                f.map(|f| {file=Some(f); 1})
            }
            3=>{drop(file.take()); Ok(0)},
            8=>{
                data.resize(count,0);
                file.as_mut().unwrap().read(&mut data).map(|n|{
                    data.truncate(n);
                    if req[12]==1{
                        data.extend_from_slice(body.get(offset..offset+n).unwrap_or_default());
                    }
                    n as u64
                })
            }
            13=>file.as_mut().unwrap().write(&body[offset..offset+count]).and_then(|n|if n==0 {
                Err(io::Error::new(io::ErrorKind::WriteZero,"failed to write whole buffer"))
            } else {Ok(n as u64)}),
            _=>return Err("invalid interface request".into()),
        };
        req[8]=req[1];
        match result {
            Ok(v)=>{req[9]=v;req[10]=0;}
            Err(e)=>{req[9]=0;req[10]=e.raw_os_error().unwrap_or(1) as u64;data=e.to_string().into_bytes();}
        }
    }
}
