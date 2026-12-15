fn filesystem_vectors(){
    use std::fs;
    use std::os::unix::fs::symlink;
    let home=tempfile::tempdir().unwrap();
    let app=home.path().canonicalize().unwrap();
    let base=app.join("modules/apple");
    let record=|case:u8|{
        for swift in [true,false]{
            let result=if swift{super::discover_swift_sources(&app)}else{super::sdk::entries(&base)};
            let mut dst=Vec::new();
            match result {
                Ok(paths)=>{
                    dst.push(0);
                    for path in paths{field(&mut dst,&path.to_str().unwrap().replace(app.to_str().unwrap(),"/app"));}
                }
                Err(msg)=>{
                    dst.push(1);
                    dst.extend(msg.replace(app.to_str().unwrap(),"/app").as_bytes());
                }
            }
            emit("directory",case,&[swift as u8],&dst);
        }
    };
    record(0);
    fs::create_dir_all(&base).unwrap();
    record(1);
    for name in ["apple/launch","Frameworks","a","a/Frameworks"]{fs::create_dir_all(base.join(name)).unwrap();}
    for name in ["a/Map.swift","a/Frameworks/Detail.swift","a.b.swift","a.txt","Z.swift",".hidden.swift","Frameworks/Skip.swift","apple/launch/Main.swift"]{
        fs::write(base.join(name),"").unwrap();
    }
    record(2);
    for (i,dest) in [&base,&base.join("Z.swift"),&app].into_iter().enumerate(){
        let link=base.join("alias");
        symlink(dest,&link).unwrap();
        record(i as u8+3);
        fs::remove_file(link).unwrap();
    }
}
