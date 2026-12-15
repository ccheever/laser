pub(crate) fn files(written:Vec<Named>,snap:&[(String,String,String)])->Result<Vec<(String,ContractOp)>,Value>{
    use crate::fe_packet::{write,Reader};
    let texts:Vec<_>=snap.iter().map(|(p,t,_)|(p.clone(),t.clone())).collect();
    let paths=declarations(&texts,false);
    let mut result=Vec::new();
    for (named,op) in written {
        let path=file_of(named.as_deref(),&op,&texts)?;
        let bytes=write(path.len(),|dst|crate::fe::cli_edit_files(&paths,path.as_bytes(),dst));
        Reader::result(&bytes)?;
        result.push((path,op));
    }
    Ok(result)
}
