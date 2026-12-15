pub(crate) fn file_of(named:Option<&str>,op:&ContractOp,texts:&[(String,String)])->Result<String,Value>{
    use crate::fe_packet::{Reader};
    let (kind,name)=op.declared();
    let data=declarations(texts,named.is_none());
    let bytes=crate::fe_packet::try_write(name.len(),|dst|crate::fe::cli_file_of(&data,named.unwrap_or("").as_bytes(),name.as_bytes(),named.is_some(),kind=="component",dst)).map_err(|message|serde_json::json!({"message":message}))?;
    Ok(String::from_utf8(Reader::result(&bytes)?.0.to_vec()).unwrap())
}
