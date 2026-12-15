pub(super) fn interfaces(out:&Path,api:&Path)->Result<(),String>{
    use std::io::{Read,Write};
    use std::fs::{self,File};
    let mut file=None::<File>;
    let mut log=vec![];
    let mut arg=vec![0;128];
    let mut req=[0;8];
    let mut seq=0;
    loop {
        let n=ffi::at_packages_interfaces(1,&log,&mut req,&mut arg).map_err(|e|format!("{e:?}"))?;
        if n<0 {
            arg.resize(u32::try_from(-n).map_err(|_|"invalid interface log")? as usize,0);
            continue;
        }
        assert_eq!((req[0],req[1]),(1,seq));
        let data=&arg[..n as usize];
        let name=||std::str::from_utf8(data).unwrap();
        let result:io::Result<(u64,Vec<u8>)>=match req[2] {
            0=>return if req[7]==0 {Ok(())} else {Err(name().to_owned())},
            6=>fs::create_dir_all(out.join(name())).map(|_|(0,vec![])),
            2=>{
                let f=match req[7] {
                    0=>File::open(out.join(name())),
                    1=>File::open(api.join(name())),
                    2=>File::create(api.join(name())),
                    _=>unreachable!(),
                };
                f.map(|f| {file=Some(f); (1,vec![])})
            }
            3=>{drop(file.take()); Ok((0,vec![]))},
            8=>{
                let mut buf=vec![0;req[6] as usize];
                file.as_mut().unwrap().read(&mut buf).map(|n|{buf.truncate(n); (n as u64,buf)})
            }
            13=>file.as_mut().unwrap().write(data).and_then(|n|if n==0 {
                Err(io::Error::new(io::ErrorKind::WriteZero,"failed to write whole buffer"))
            } else {Ok((n as u64,vec![]))}),
            _=>unreachable!(),
        };
        let (raw,errno,bytes)=match result {
            Ok((v,bytes))=>(v,0,bytes),
            Err(e)=>(0,e.raw_os_error().unwrap_or(1) as u64,e.to_string().into_bytes()),
        };
        let pos=log.len() as u64+64;
        for x in [1,seq,req[2],req[3],raw,errno,pos,bytes.len() as u64] {
            log.extend(x.to_le_bytes());
        }
        log.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
        log.extend(bytes);
        seq+=1;
    }
}
