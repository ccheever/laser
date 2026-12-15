fn test_files(file:&Path)->Vec<PathBuf>{
    let own=file.with_extension("test.contract");
    let name=file.file_name().unwrap_or_default().as_encoded_bytes();
    let mut paths=Vec::new();
    if crate::dt_ffi::dt_verify_list(name,file.parent().is_some()).unwrap(){
        paths=std::fs::read_dir(file.parent().unwrap()).into_iter().flatten()
            .filter_map(|e|e.ok().map(|e|e.path())).collect();
    }
    let mut data=Vec::new();
    let mut ends=Vec::new();
    for p in &paths {
        data.extend(p.as_os_str().as_encoded_bytes());
        ends.push(data.len().try_into().unwrap());
    }
    let mut ids=vec![0;paths.len()];
    let n=crate::dt_ffi::dt_verify_files(own.as_os_str().as_encoded_bytes(),&data,&ends,&mut ids).unwrap();
    let mut list=vec![file.to_path_buf(),own];
    list.extend(ids[..n as usize].iter().map(|&i|paths[i as usize].clone()));
    list
}
