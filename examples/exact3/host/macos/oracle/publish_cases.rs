mod prebuilt { pub(super) const DIRECTORY:&str="MacHostPack"; }
#[path="stock_publish.rs"] mod rust_publish;
#[path="k_publish.rs"] mod port_publish;

fn compare_publication(){
    use std::fs;
    let root=Path::new("publish-input");
    let mut count=0;
    for mode in 0..10{
        let run=|port:bool|{
            fs::create_dir(root).unwrap();
            let stage=tempfile::tempdir_in(root).unwrap();
            let a=stage.path().join("Sample.app");
            let image=stage.path().join("Sample.dmg");
            let pack=stage.path().join(prebuilt::DIRECTORY);
            let old=root.join("Sample.app");
            fs::create_dir(&a).unwrap();
            fs::write(a.join("version"),"new").unwrap();
            fs::create_dir(&pack).unwrap();
            fs::write(pack.join("host.a"),"archive").unwrap();
            if mode!=2 {fs::write(&image,"dmg").unwrap()}
            if mode==1 || mode==3 {
                fs::create_dir(&old).unwrap();
                fs::write(old.join("version"),"previous").unwrap();
            }
            if mode==3{fs::create_dir(root.join("Sample.dmg")).unwrap()}
            if mode==4{std::os::unix::fs::symlink("Sample.app",root.join("Sample.dmg")).unwrap()}
            if (5..=7).contains(&mode){
                let previous=root.join(prebuilt::DIRECTORY);
                fs::create_dir(&previous).unwrap();
                fs::write(previous.join(if mode==5{"notes"}else{"host.a"}),"old").unwrap();
                if mode==6{fs::create_dir(previous.join("host.json")).unwrap()}
            }
            let mut paths=vec![a.as_path(),image.as_path(),pack.as_path()];
            if mode==8{paths.push(a.as_path())} // force failure after three installs
            if mode==9{paths.push(old.as_path())}
            let answer=if port{port_publish::publish(stage,root,&paths)}else{rust_publish::publish(stage,root,&paths)};
            let files=["Sample.app/version","Sample.dmg","MacHostPack/host.a","MacHostPack/notes"].map(|name|fs::read(root.join(name)).ok());
            fs::remove_dir_all(root).unwrap();
            (answer,files)
        };
        assert_eq!(run(false),run(true),"publication {mode}");
        count+=1;
    }
    let source=root.join("source");
    let target=root.join("target");
    fs::create_dir_all(source.join("one/two")).unwrap();
    fs::write(source.join("a"),"hello").unwrap();
    fs::write(source.join("one/two/three"),"world🌍").unwrap();
    std::os::unix::fs::symlink("a",source.join("alias")).unwrap();
    for path in [&source,&source.join("a"),&root.join("missing")]{
        assert_eq!(rust_publish::directory_bytes(path).map_err(|e|e.to_string()),
            port_publish::directory_bytes(path).map_err(|e|e.to_string()));
        count+=1;
    }
    for mode in 0..5{
        let run=|port:bool|{
            if mode==1||mode==2{fs::create_dir_all(&target).unwrap()}
            if mode==1{fs::write(target.join("a"),"original").unwrap()}
            if mode==2{fs::create_dir_all(target.join("a")).unwrap()}
            if mode==3{fs::write(&target,"file").unwrap()}
            let input=if mode==4{root.join("missing")}else{source.clone()};
            let result=if port{port_publish::copy_dir_recursive(&input,&target)}else{rust_publish::copy_dir_recursive(&input,&target)};
            let bytes=["a","one/two/three","alias"].map(|s|fs::read(target.join(s)).ok());
            if target.is_dir(){fs::remove_dir_all(&target).unwrap()}else if target.exists(){fs::remove_file(&target).unwrap()}
            (result,bytes)
        };
        assert_eq!(run(false),run(true),"copy {mode}");count+=1
    }
    fs::write("publish_count",count.to_string()).unwrap();
}
