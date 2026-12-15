fn snapshot(mut file:File,blob:Blob)->Result<Vec<u8>>{
    let mut bytes=Vec::new();
    let mut error=None;
    let (mut op,mut status,mut length)=(0,0,0);
    loop {
        op=delivery_k::assets::del_snapshot(op,status,blob.bytes,length).unwrap();
        let reply=match op {
            1=>file.metadata().map(|m|length=m.len()),
            2=>bytes.try_reserve_exact(length.try_into().map_err(|_|Error::BlobLength)?)
                .map(|_|bytes.resize(length as usize,0)).map_err(io::Error::other),
            3=>file.read_exact(&mut bytes),
            4=>file.read_exact(&mut [0]),
            5=>{
                status=match transfer_blob(bytes.as_slice(),blob,io::sink()){
                    Ok(())=>0,Err(Error::BlobDigest)=>3,Err(e)=>return Err(e)
                };
                continue
            },
            6=>return Ok(bytes),
            7=>return Err(Error::BlobLength),
            8=>return Err(Error::Io(error.unwrap())),
            9=>return Err(Error::BlobDigest),
            _=>unreachable!(),
        };
        status=match reply{
            Ok(())=>0,Err(e)=>{
                let status=if e.kind()==io::ErrorKind::UnexpectedEof{1}else{2};
                error=Some(e);
                status
            }
        };
    }
}
