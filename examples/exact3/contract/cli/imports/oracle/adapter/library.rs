fn lookup<'a>(paths:bool,inputs:impl Iterator<Item=&'a [u8]>,query:&'a [u8])->usize{
    let (ids,_)=key_rows(paths,inputs.chain([query]));
    *ids.last().unwrap() as usize
}

fn target_file(mode:u32,manifest:&str,query:&str)->Option<String>{
    let n=manifest.len();
    let mut dst=vec![0;n+128];
    let len=cli_k::exports::cli_package_json(mode,manifest.as_bytes(),query.as_bytes(),
        &mut vec![0;7*n],&mut vec![0;n],&mut dst).unwrap();
    if len == -3 { return None }
    dst.truncate(usize::try_from(len).unwrap());
    Some(String::from_utf8(dst).unwrap())
}
