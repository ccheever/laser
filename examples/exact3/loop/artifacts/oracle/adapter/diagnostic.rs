fn artifact_json_error(doc:&[u8],error:u64)->String{
    let mut buffer=[0;192];
    let size=art_abi::lo_artifacts_diagnostic(doc,error,&mut buffer).unwrap() as usize;
    std::str::from_utf8(&buffer[..size]).unwrap().to_owned()
}
