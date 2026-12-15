pub(crate) fn write_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    let dir=path.parent().unwrap();
    let mut job=[0;5];
    let (mut op,mut status,mut count)=(0,0,0);
    let mut temp:Option<NamedTempFile>=None;
    let mut directory=None::<File>;
    let mut error=None;
    loop {
        op=delivery_k::record::del_replace(&mut job,op,status,count,bytes.len() as u64).unwrap();
        let reply=match op {
            1=>NamedTempFile::new_in(dir).map(|file|{temp=Some(file);0}),
            2=>temp.as_mut().unwrap().write(&bytes[job[1] as usize..]),
            3=>temp.as_ref().unwrap().as_file().sync_all().map(|_|0),
            4=>match temp.take().unwrap().persist(path){
                Ok(_)=>Ok(0),
                Err(e)=>{temp=Some(e.file);Err(e.error)}
            },
            5=>File::open(dir).map(|f|{directory=Some(f);0}),
            6=>directory.as_ref().unwrap().sync_all().map(|_|0),
            7=>temp.take().unwrap().close().map(|_|0),
            8=>return Ok(()),
            9=>return Err(Error::Io(error.unwrap())),
            10=>return Err(Error::SyncDirectory(error.unwrap())),
            13=>return Err(Error::Io(io::ErrorKind::WriteZero.into())),
            _=>panic!("invalid publication request {op}"),
        };
        (status,count)=match reply {
            Ok(n)=>(0,n as u64),
            Err(e)=>{
                let tag=if e.kind()==io::ErrorKind::Interrupted {1} else {2};
                if op!=7 {error=Some(e);}
                (tag,0)
            }
        };
    }
}
