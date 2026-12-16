#[test]
fn inventory_vectors() {
    use serde_json::json;
    let mut cases = vec![];
    let mut path = |p: &str, d: &str| {
        cases.push(json!(["path",p,d,crate::under(p,d),crate::validate_path(p).is_ok(),crate::lockfiles::input(p)]));
    };
    for p in ["", "/", ".", "./x", "..", "p/../x", "p/..", "p/./", ".x", "p/.../x", "p//x", "p", "pp", "p/z", "Cargo.toml", "Cargo.lock", "cargo.lock", "Cargo.lock/", "Cargo.lockx", "xCargo.lock", "xCargo.toml", "/Cargo.lock", "a/Cargo.toml", "a/Cargo.lock", "a/Cargo.lock\0", "é/\n"] {
        path(p,"p");
    }
    path("", "");
    path("xyz", "");
    path("ab", "abc");
    for line in include_str!("tests/lock.rs").lines().chain(include_str!("../tests/lockfiles.rs").lines()) {
        for p in line.split('"').filter(|s| s.ends_with("Cargo.toml") || s.ends_with("Cargo.lock")) {
            path(p, "leaf");
        }
    }
    let mut seed = 7521u32;
    for _ in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let s:String=(0..12).map(|i| b"/.ab"[((seed>>(2*i)) & 3) as usize] as char).collect();
        path(&s, &s[..3]);
    }
    let mut query = |s:&str,name:&str| {
        let got=crate::lock::projection(s,&[name].into());
        cases.push(json!(["lock",s,name,got]));
    };
    let fixture=include_str!("tests/lock.rs").split("let before = ").nth(1).unwrap().lines().next().unwrap();
    let before:String=serde_json::from_str(fixture.trim_end_matches(';')).unwrap();
    for name in ["app","middle","remote","unrelated"] {
        query(&before,name);
        query(&before.replace("1.0.0","2.0.0"),name);
        query(&before.replace("dependencies = ['remote 1.0.0']", "dependencies = []"),name);
    }
    query(&before.replace("'remote 1.0.0'", "'missing'"),"app");
    let repo=crate::tests::Repo::new();
    let lock=std::fs::read_to_string(repo.directory.path().join("Cargo.lock")).unwrap();
    query(&lock,"leaf");
    query(&format!("{lock}\n# same resolution\n"),"leaf");
    for s in ["not a lock","version = 9\npackage = []","version=3\npackage=[]","version=4",
        "version=4\npackage=[{}]","version='4'\npackage=[]","version=4294967300\npackage=[]",
        "version=4\npackage=[{name='x',version='0',dependencies=[3]}]",
        "version=4\npackage=[{name='x',version='0',dependencies='x'}]",
        "version=4\npackage=[{name='x',version='0',source=3}]",
        "version=4\npackage=[{name='x',version='0'},{name='x',version='0'}]",
        "version=4\npackage=[{name='x',version='0',dependencies=['x']},{name='x',version='2'}]",
        "version=4\npackage=[{name='x',version='0',dependencies=['x 0','x 0']}]",
        "version=4\npackage=[{name='x',version='0',source=\"a\\t\\n\\r\\u0000\\u001F\\u0301é\\\\\\\"\"}]",
        "version=3\npackage=[{name=' z',version='0',dependencies=['x']},{name='x',version='2',dependencies=['z']}]",
        "version=3\npackage=[{name='x',version='0',dependencies=['z','a','a']},{name='z',version='1',dependencies=['x']},{name='a',version='0'}]"] {
        query(s,"x");
    }
    query("version=4\npackage=[{name='x',version=0}]","x");
    query("version=4\npackage=[{name='x',version='0'}]","x");
    for n in [1,8] {
        let root=tempfile::tempdir().unwrap();
        let git=crate::test_environment::command_in("git",root.path()).args(["init","-q"]).status().unwrap();
        assert!(git.success());
        let mut listing=String::new();
        for i in 0..n {
            let path=root.path().join(format!("p{i}"));
            std::fs::create_dir_all(path.join("src")).unwrap();
            std::fs::write(path.join("src/lib.rs"),"").unwrap();
            let manifest=format!("[workspace]\n[package]\nname='p{i}'\nversion='0.1.0'\nedition='2021'\n");
            std::fs::write(path.join("Cargo.toml"),manifest).unwrap();
            assert!(crate::test_environment::command_in("cargo",&path).args(["generate-lockfile","--offline"]).status().unwrap().success());
            listing.push_str(&format!("p{i}/Cargo.lock\0"));
        }
        for reps in [1,2] {
            let report=crate::lockfiles::check_runs(root.path(),reps).unwrap();
            cases.push(json!(["locks",listing,reps,report]));
        }
    }
    for parts in [vec![],vec![""],vec!["x","yb"],vec!["xy","b"],vec!["leaf/input.bin","binary\0\n"],vec!["absent","name"],vec!["é","🔥"]] {
        cases.push(json!(["digest",parts,crate::tree::digest(parts.iter().map(|x|x.as_bytes()))]));
    }
    for n in [55,56,63,64,65,257] {
        let s="y".repeat(n);
        cases.push(json!(["digest",[s],crate::tree::digest([s.as_bytes()])]));
    }
    let inputs=crate::tree::Inputs::from([("a".into(),crate::tree::Input::fixture("a",Ok(vec![])))]);
    for names in [vec![],vec!["a"],vec!["b"],vec!["a","b"]] {
        let names=names.iter().map(|n| n.to_string()).collect::<std::collections::BTreeSet<_>>();
        let key=crate::tree::content_key(&inputs,&names,"identity");
        let vals=names.iter().map(|n| (n,inputs.get(n).map(|i|&i.fingerprint))).collect::<Vec<_>>();
        cases.push(json!(["content",vals,key]));
    }
    #[path="../build.rs"]
    mod build;
    for data in [
        vec![("src/a.z","xx"),("src/a/b","y"),("Cargo.toml","manifest"),("build.rs","ignored")],
        vec![("Cargo.toml",""),("src/lib.rs","lib\0")],
        vec![("src/a",""),("src/z","text"),("Cargo.toml","manifest")],
    ] {
        let root=tempfile::tempdir().unwrap();
        for (key,value) in &data {
            let path=root.path().join(key);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path,value).unwrap();
        }
        cases.push(json!(["build",data,build::implementation_key(root.path())]));
    }
    let work=crate::work::Work::default();
    let tree=crate::gate::tree_id(repo.directory.path(),None).unwrap().0;
    for _ in 0..2 {
        let listing=work.listing(repo.directory.path(),&tree,None).unwrap();
        let counts=work.counts();
        cases.push(json!(["work",tree,listing,counts.object_id_lookups,counts.git_subprocesses]));
    }
    let selection=crate::work::SelectionWork::default();
    selection.closures(u64::MAX);
    selection.closures(3);
    selection.dependency_edges(3);
    selection.path_checks(4);
    selection.steps(5);
    selection.cargo_input_probes(6);
    selection.projection_builds(7);
    let sc=selection.counts();
    cases.push(json!(["selection",[sc.closures,sc.dependency_edges,sc.path_checks,sc.steps,sc.cargo_input_probes,sc.projection_builds]]));
    let work=std::rc::Rc::new(crate::work::Work::default());
    let root=repo.directory.path();
    let files=work.listing(root,&tree,None).unwrap();
    let inputs=crate::tree::inventory_with(root,&tree,None,work).unwrap();
    for entry in files.split_terminator('\0') {
        let (_,name)=entry.split_once('\t').unwrap();
        let item=&inputs[name];
        cases.push(json!(["entry",entry,name,item.oid(),item.executable,item.link.is_some()]));
    }
    let item=&inputs["leaf/src/lib.rs"];
    crate::tree::prefetch([item,item]).unwrap();
    let batch=std::process::Command::new("git").current_dir(root).args(["cat-file","blob",item.oid()]).output().unwrap();
    assert!(batch.status.success());
    let actual=std::str::from_utf8(item.bytes().unwrap()).unwrap();
    let raw=format!("{} blob {}\n{}\n",item.oid(),batch.stdout.len(),String::from_utf8(batch.stdout).unwrap());
    cases.push(json!(["blob",raw,item.oid(),actual]));
    for listing in ["missing","missing\0","missing\0\n\n\n\n","missing\0\n\n\n\n\n","missing\01 2 3\n4 5 6\n7 8 9\n10\n\n"] {
        let result=crate::tree::stat_changes(root,listing,Default::default());
        let status=match result.as_ref().map_err(String::as_str) {
            Err("invalid index stat entry")=>1,
            Err("invalid index stat fields")=>2,
            Ok(dirty) if dirty.contains("missing")=>4,
            other=>panic!("{other:?}"),
        };
        cases.push(json!(["stat",listing,status]));
    }
    for text in ["","{","{\n\"pid\":", "{\n\"pid\": 0,\n}", "null", "{\"pid\":5,\"expires\":6}"] {
        #[derive(serde::Deserialize)]
        #[allow(dead_code)]
        struct Holder {pid:u32,expires:u64}
        let parsed=serde_json::from_slice::<Holder>(text.as_bytes());
        let (status,line,column,message)=match parsed {
            Ok(_)=>(0,0,0,String::new()),
            Err(e)=>(3,e.line(),e.column(),e.to_string()),
        };
        let cursor=if line==0 {0} else {text.split_inclusive('\n').take(line-1).map(str::len).sum::<usize>()+column};
        let holder=repo.directory.path().join("holder.json");
        std::fs::write(&holder,text).unwrap();
        let err=crate::read_json::<Holder>(&holder).err();
        if status==3 {assert!(err.unwrap().contains(&message));}
        cases.push(json!(["cache",text,status,cursor,message,line,column]));
    }
    #[derive(serde::Deserialize,Debug)]
    #[serde(deny_unknown_fields)]
    #[allow(dead_code)]
    struct Policy { mode: Mode }
    #[derive(serde::Deserialize,Debug)]
    enum Mode { On }
    for source in ["extra=0", "mode='Off'", "mode=", "mode=3", ""] {
        let error=toml::from_str::<Policy>(source).unwrap_err();
        cases.push(json!(["diagnostic",1,"a/é.toml",error.message(),error.to_string(),crate::table_error("a/é.toml",error)]));
    }
    for path in ["","..","/a\n\t\"","./a\u{a0}"] {
        cases.push(json!(["diagnostic",0,path,"","",crate::validate_path(path).unwrap_err()]));
    }
    for (tag,path) in [(2,"src"),(3,"Cargo.toml")] {
        let error=crate::read_json::<String>(Path::new(path)).unwrap_err();
        let display=if tag==2 {std::fs::read(path).unwrap_err().to_string()}
            else {serde_json::from_slice::<String>(&std::fs::read(path).unwrap()).unwrap_err().to_string()};
        cases.push(json!(["diagnostic",tag,path,"",display,error]));
    }
    std::fs::write(std::env::var("LO_VECTORS").unwrap(),serde_json::to_string_pretty(&cases).unwrap()).unwrap();
}
