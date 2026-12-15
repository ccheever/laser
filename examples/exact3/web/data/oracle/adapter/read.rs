    use std::io::Read;
    let mut job=super::DataJob::new(7);
    let file=std::fs::File::open(path);
    if job.complete(file.is_ok())==11 {return Err(format!("cannot read {name}: {}",file.unwrap_err()))}
    assert_eq!(job.operation(),8);
    let mut file=file.unwrap().take(k::web_data_module_limit().unwrap());
    let mut bytes=Vec::new();
    let read=file.read_to_end(&mut bytes);
    assert_eq!(job.complete(read.is_ok()),9);
    drop(file);
    let status=job.complete(read.is_ok());
    if status==11 {return Err(format!("cannot read {name}: {}",read.unwrap_err()))}
    if !k::web_data_read_module(bytes.len() as u64).unwrap() {
        return Err(format!("{name} exceeds {} KiB limit",(k::web_data_module_limit().unwrap()-1)/1024));
    }
    Ok(bytes)
}
