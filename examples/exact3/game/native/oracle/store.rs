fn code<T>(r:Result<T,Refusal>)->u32{
    match r {Ok(_)=>100,Err(Refusal::Unavailable)=>101,Err(Refusal::Quota{..})=>102,Err(Refusal::Fault)=>103,Err(Refusal::Name)=>104}
}
fn main(){
    let root=std::env::temp_dir().join("native-store-traces");
    let _=fs::remove_dir_all(&root);
    fs::create_dir(&root).unwrap();
    for seed in [0,1,2,4,6]{
        for missing in 0..=2{
            for trash in [true,false]{
                if missing!=0 && trash {continue}
                let path=root.join("a/b");
                let _=fs::remove_dir_all(root.join("a"));
                fs::create_dir_all(path.ancestors().nth(missing).unwrap()).unwrap();
                let temp=path.join(".exact-tmp-abc");
                if trash{fs::write(&temp,b"x").unwrap()}
                let result=match seed{
                    1=>DirectoryStore::open_seeded(&path,DirectorySeed::CleanupUnlocked),
                    2=>DirectoryStore::open_seeded(&path,DirectorySeed::ParentFlushFailsOnce),
                    4=>DirectoryStore::open_seeded(&path,DirectorySeed::SkipParentFlush),
                    6=>DirectoryStore::open_seeded(&path,DirectorySeed::DirectoryOpenFails),
                    _=>DirectoryStore::open(&path)
                };
                let parents=result.as_ref().ok().map_or(0,|store| {
                    let n=store.steps().iter().filter(|&&step|step==Step::ParentDirectoryFlush).count();
                    if n>0 {assert_eq!(n,path.ancestors().count()-1);1}else{0}
                });
                println!("opening {seed} {missing} {trash} {} {parents} {} {}",code(result),temp.exists(),path.is_dir());
            }
        }
    }
    let path=root.join("store");
    let mut db=DirectoryStore::open(&path).unwrap();
    for op in 1..=3{
        for seed in [0,5,6]{
            for existed in [true,false]{
                for name in [".bad","saved"]{
                    let _=fs::remove_file(path.join("blob-7361766564"));
                    db=DirectoryStore::open(&path).unwrap();
                    if existed{db.put("saved",b"before").unwrap()}
                    if seed==5{db=db.seeded(DirectorySeed::SkipMissingDropFlush)}
                    if seed==6{db=db.seeded(DirectorySeed::DirectoryOpenFails)}
                    db.take_steps();
                    let status=match op{
                        1=>code(db.put(name,b"after")),
                        2=>match db.get(name){Ok(None)=>105,other=>code(other)},
                        _=>code(Store::drop(&mut db,name))
                    };
                    let flushed=op==3&&db.steps().contains(&Step::DirectoryFlush);
                    println!("blob {op} {seed} {existed} {name} {status} {flushed}");
                }
            }
        }
    }
    let mut db=DirectoryStore::open(root.join("names")).unwrap();
    let input=["z","Z","a","_","a.a","a2","a-","Aa","b","0","9","aa"];
    for s in input{db.put(s,b"").unwrap()}
    print!("order");
    for s in db.names().unwrap(){print!(" {}",input.iter().position(|x|*x==s).unwrap())}
    println!();
}
