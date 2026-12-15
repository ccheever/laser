fn evaluate(workspace:&Path, args:&[String], _bytes:&[u8], cuts:&[u32])
        -> (Vec<u32>,Vec<u8>,Vec<u8>) {
    let mut words=vec![cargo_options_end(args) as u32];
    for key in ["-p","--target","--target-dir"] {
        words.push(flag(args,key).map_or(u32::MAX,|value|
            args.iter().position(|a|std::ptr::eq(a.as_str(),value)).unwrap() as u32));
    }
    for config in recipe_configs(args) {
        let start=config.as_ptr() as usize;
        let i=args.iter().position(|a| {
            let p=a.as_ptr() as usize;
            start>=p && start+config.len()==p+a.len()
        }).unwrap();
        let lo=cuts[i]+(start-args[i].as_ptr() as usize) as u32;
        words.extend([lo,lo+config.len() as u32]);
    }
    let frame=|result:Result<PathBuf>| match result {
        Ok(path)=>[&[0u8][..],path.as_os_str().as_encoded_bytes()].concat(),
        Err(Failure::Internal(text))=>[&[4u8][..],text.as_bytes()].concat(),
        Err(other)=>panic!("unexpected failure {other:?}"),
    };
    (words,frame(archive_directory(workspace,args)),frame(archive_path(workspace,args)))
}
