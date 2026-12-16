#[path = "tx_file_map.rs"]
pub(crate) mod tx_file_map;

// Convert once per split. Earlier successful publications remain visible
// even when a later provider returns an error.
pub(crate) fn with_tx_files<T>(files:&mut tx_file_map::Files,
    run:impl FnOnce(&mut Vec<u8>)->T)->T{
    let mut flat=tx_file_map::flat(files);
    let result=run(&mut flat);
    *files=tx_file_map::unflat(&flat);
    result
}

pub(crate) fn file_output(size:usize,mut call:impl FnMut(&mut [u8])->Result<i64,transaction_k::LaserError>)
    ->Result<Vec<u8>,i64>{
    let mut out=vec![0;size.saturating_add(64).min(u32::MAX as usize)];
    loop{
        let n=call(&mut out).unwrap();
        if n==-1{out.resize(tx_grow(out.len()).map_err(|_|-1i64)?,0);continue}
        if n<0{return Err(n)}
        out.truncate(usize::try_from(n).unwrap());
        return Ok(out)
    }
}

fn file_error(code:i64,missing:bool,path:&str)->String{
    assert_eq!(code,-4);
    write_tx(path.len(),|dst|transaction_k::web_transaction_files_error(
        missing,path.as_bytes(),dst)).unwrap()
}

pub(crate) fn file_read(flat:&[u8],path:&str)->Result<String,String>{
    let bytes=file_output(4096,|dst|transaction_k::web_transaction_files_read(flat,path.as_bytes(),dst))
        .map_err(|code|file_error(code,true,path))?;
    String::from_utf8(bytes).map_err(|e|e.utf8_error().to_string())
}

pub(crate) fn file_publish(flat:&mut Vec<u8>,path:&str,content:&[u8],tag:Option<&str>)
    ->Result<std::ops::Range<usize>,String>{
    let mut span=[0;2];
    *flat=file_output(flat.len()+content.len()+path.len()+tag.unwrap_or("").len(),|dst|
        transaction_k::web_transaction_files_publish(flat,path.as_bytes(),content,
            tag.unwrap_or("").as_bytes(),tag.is_some(),&mut span,dst))
        .map_err(|code|file_error(code,false,path))?;
    Ok(span[0] as usize..span[1] as usize)
}
