// Appended to a private copy of the unmodified pool module in the oracle
// example. The copied implementation stays in the module's privacy scope.
pub fn capture() {
    capture_rows();
    use std::cell::RefCell;
    struct Trace(RefCell<Vec<u8>>);
    impl Simctl for Trace {
        fn run(&self, args: &[&str]) -> Result<String,String> {
            self.0.borrow_mut().push(match args[0] {
                "erase"=>2,"boot"=>3,"bootstatus"=>5,_=>panic!("{args:?}")
            });
            Ok(String::new())
        }
    }
    let pool=Pool{
        root: PathBuf::new(),
        registry: Registry::at(PathBuf::new()),
        sim: Trace(RefCell::new(vec![])),
    };
    let mut row=Row{name:format!("{PREFIX}test"),id:"d".into(),app:None,
                    alternate:None,container:None,idle:0,disposable:false};
    let mut n=0;
    for idle in [0,1,3,600003,u64::MAX] {
        row.idle=idle;
        for now in [0,2,3,4,600002,600003,u64::MAX] {
            let result=Pool::<Trace>::expired(&row,now);
            println!("pub fn test_ios_pool_time_{n}() -> bool:\n\treturn ios_expired(idle: {idle}, now: {now})=={result}");
            n+=1;
        }
        for app in [false,true] {
            row.app=app.then(||"host.app".into());
            for booted in [false,true] {
                pool.sim.0.borrow_mut().clear();
                pool.boot(&row,booted,&mut |s| {
                    pool.sim.0.borrow_mut().push(match s{
                        "simulator boot"=>1,"simulator bootstatus"=>4,_=>panic!("{s}")
                    });
                    Ok(())
                }).unwrap().unwrap();
                println!("pub fn test_ios_pool_boot_{n}() -> bool:");
                let mut prev=0;
                for &next in pool.sim.0.borrow().iter().chain([0].iter()) {
                    println!("\tif ios_boot(prev: {prev}, booted: {booted}, app: {app}, idle: {idle})!={next}: return false");
                    prev=next;
                }
                println!("\treturn true");
                n+=1;
            }
        }
    }
    let list=serde_json::json!({"devices":{"os":[{"name":row.name,"udid":"d"}]}});
    for disposable in [false,true] {
        row.disposable=disposable;
        for pending in [false,true] {
            row.id=if pending {String::new()} else {"d".into()};
            for (name,matched,same) in [(format!("{PREFIX}test"),true,true),
                                        (format!("{PREFIX}other"),!pending,false),
                                        ("bogus".into(),!pending,false)] {
                row.name=name;
                let prefix=row.name.starts_with(PREFIX);
                let status=match pool.device(&row,&list) {
                    Ok(None)=>0, Ok(Some(_))=>1, Err(_)=>2
                };
                println!("pub fn test_ios_pool_owner_{n}() -> bool:\n\treturn ios_authority(pending: {pending}, disposable: {disposable}, valid_prefix: {prefix}, matched: {matched}, same_name: {same})=={status}");
                n+=1;
            }
        }
    }
    row.id="abc".into();
    for path in ["","/outside/private","abc/data/Containers/Data/Application/x",
        "/abc/data/Containers/Data/Application/","/abc/data/Containers/Data/Application/x",
        "/abc/data/Containers/Data/Application/..","/../abc/data/Containers/Data/Application/x",
        "/abc/data/Containers/Data/Application/...","/abc/data/Containers/Data/Application",
        "/def/data/Containers/Data/Application/x","/abc/data/Containers/Data/Application/../y"] {
        let accepted=pool.container(&row,Path::new(path)).is_ok();
        println!("pub fn test_ios_pool_path_{n}() -> bool:\n\tfacets fuel\n\treturn ios_container(id: b\"abc\", path: b\"{path}\")=={accepted}");
        n+=1;
    }
}

fn capture_rows(){
    for i in 0..16 {
        let row=Row{
            name:format!("{PREFIX}a\"b"),id:if i%2==0 {"".into()} else {"phone".into()},
            app:(i&1!=0).then(||"test".into()),alternate:(i&2!=0).then(||"alt".into()),
            container:(i&4!=0).then(||PathBuf::from("/tmp/a\nb")),idle:u64::MAX-i,
            disposable:i&8!=0
        };
        let json=serde_json::to_vec(&row).unwrap();
        let resource=row.resource();
        println!("pub fn test_ios_row_{i}() -> bool:\n\tfacets fuel\n\tvar dst: FixedArray[u8,256]=fixed_new()");
        println!("\tlet n=ios_row(name: b{:?}, id: b{:?}, app: b\"test\", alternate: b\"alt\", container: b\"/tmp/a\\nb\", primary: {}, secondary: {}, path: {}, idle: {}, disposable: {}, edit dst: dst.as_mut_slice())",
            row.name,row.id,row.app.is_some(),row.alternate.is_some(),row.container.is_some(),row.idle,row.disposable);
        println!("\tif n!={} or not dst.as_slice().eq_at(0,b\"{}\"): return false",json.len(),crate::literal(&json));
        println!("\tif ios_resource(id: b{:?}, name: b{:?}, edit dst: dst.as_mut_slice())!={}: return false",row.id,row.name,resource.len());
        println!("\treturn dst.as_slice().eq_at(0,b{:?})",resource);
    }
}
