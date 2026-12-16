struct ReadReply<T>{
    decoded:Option<T>,
    boot:Option<BootRecord>,
    checkpoint:Option<Checkpoint>,
    current:bool,
}

fn document<T:DeserializeOwned>(kind:u32,path:&Path,limit:usize,prior:Option<&Checkpoint>,
                              owner:Option<[u8;32]>)->Result<ReadReply<T>>{
    let mut reply=ReadReply{decoded:None,boot:None,checkpoint:None,current:false};
    let mut file=None;
    let mut metadata=None;
    let mut modified=None;
    let mut length=0;
    let mut expected=prior.map_or(0,|p|p.length);
    let mut buffer=vec![];
    let mut op=0;
    let mut value=false;
    let mut error=None;
    loop{
        op=delivery_k::files::del_document(kind,op,error.is_some(),value,length,expected,limit as u64).unwrap();
        match op{
            9|10=>{reply.current=op==9;return Ok(reply)},
            11=>return Err(error.unwrap()),
            12=>return Err(crate::directory::invalid("delivery checkpoint is oversized; restore a valid record")),
            13=>return Err(Error::LaunchRecord),
            14=>return Err(crate::directory::invalid("delivery checkpoint changed length during reading")),
            15=>return Err(Error::StaleTrust),
            16=>return Err(Error::StoreOwner),
            _=>{}
        }
        error=(||->Result<()>{
            match op{
                1=>{file=open(path)?;value=file.is_some();},
                2=>{let m=file.as_ref().unwrap().metadata()?;length=m.len();metadata=Some(m);},
                3=>{
                    let time=metadata.as_ref().unwrap().modified()?;
                    value=prior.is_some_and(|p|p.modified==time);
                    modified=Some(time);
                },
                4=>length=file.as_ref().unwrap().metadata()?.len(),
                5=>{
                    expected=length;
                    buffer.resize(if kind==1 {CHECKPOINT_BYTES}else{length as usize},0);
                    file.as_mut().unwrap().read_exact(&mut buffer)?;
                    value=delivery_k::record::del_checkpoint(&buffer).unwrap();
                },
                6=>{
                    let data=if kind==1 {&buffer[1..CHECKPOINT_BYTES-1]}else{buffer.as_slice()};
                    if kind==3 {reply.boot=Some(serde_json::from_slice(data)?);}
                    else {reply.decoded=Some(serde_json::from_slice(data)?);}
                },
                7=>{
                    let handle=Handle::from_file(file.take().unwrap())?;
                    value=prior.is_some_and(|p|p.handle==handle);
                    reply.checkpoint=Some(Checkpoint{handle,length:metadata.as_ref().unwrap().len(),modified:modified.unwrap()});
                },
                8=>{
                    let b=reply.boot.as_mut().unwrap();
                    value=delivery_k::record::del_restore_boot(std::slice::from_mut(&mut b.targets_floor),
                        b.active.map_or(0,|r|r.id.sequence),&b.owner,&owner.unwrap()).unwrap();
                },
                _=>unreachable!()
            }
            Ok(())
        })().err();
    }
}

pub(crate) fn read_bounded<T:DeserializeOwned>(path:&Path,limit:usize)->Result<Option<T>>{
    Ok(document(0,path,limit,None,None)?.decoded)
}
pub(crate) struct Checkpoint {
    handle:Handle,
    length:u64,
    modified:SystemTime,
}
impl Checkpoint {
    pub fn read<T:DeserializeOwned>(path:&Path,limit:usize)->Result<Option<(T,Self)>>{
        let r=document(1,path,limit,None,None)?;
        Ok(r.decoded.zip(r.checkpoint))
    }
    pub fn is_current(&self,path:&Path)->Result<bool>{
        Ok(document::<()>(2,path,0,Some(self),None)?.current)
    }
}
