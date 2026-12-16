
#[test]
fn at_ci_probe_jobs(){
    assert_eq!(recipe_runner::core_error(io::Error::other("probe")).to_string(),"cannot count Apple build cores: probe");
    let entries:Vec<_>=["a","b","a"].iter().enumerate().map(|(i,name)|Entry {
        args:strings(&["--target-dir",name]),archive:PathBuf::new(),key:i.to_string(),
    }).collect();
    let serial=recipe_runner::run(&entries,1,|e,_|Ok(e.key.clone())).unwrap();
    assert_eq!(serial,["0","1","2"]);
    let same_dir=[&entries[0],&entries[2]];
    let serial_zero:Vec<_>=same_dir.iter().map(|e|Entry {
        args:strings(&["--target-dir","a"]),archive:PathBuf::new(),key:e.key.clone(),
    }).collect();
    assert_eq!(recipe_runner::run(&serial_zero,0,|e,n|Ok((e.key.clone(),n))).unwrap(),
               [("0".to_owned(),0),("2".to_owned(),0)]);
    let none=recipe_runner::run(&entries,0,|_,_|->Result<()>{panic!("unexpected zero-job worker")}).unwrap();
    assert!(none.is_empty());
    let failed=recipe_runner::run(&entries,2,|_,_|Err::<(),_>("deliberate refusal".into()));
    assert_eq!(failed.unwrap_err().to_string(),"deliberate refusal");
    let n=std::thread::available_parallelism().unwrap().get();
    assert_eq!(recipe_runner::job_limit().unwrap(),n.min(std::env::var("CARGO_BUILD_JOBS").unwrap().parse().unwrap()));
    assert_eq!(recipe_runner::jobs_for(4,"0").unwrap_err().to_string(),"set CARGO_BUILD_JOBS to a nonzero integer or default");
}

#[test]
fn at_ci_probe_snapshot(){
    let mut snapshot=Snapshot::default();
    let manifest=root().join("Cargo.toml");
    snapshot.watch(&manifest).unwrap();
    snapshot.watch(&root().join("./Cargo.toml")).unwrap();
    snapshot.watch(&root().join(".at_ci_absent_probe")).unwrap();
    assert_eq!(snapshot.watched(),2);
    assert!(snapshot.present().eq([manifest.as_path()]));
    snapshot.verify().unwrap();
}

#[test]
fn at_ci_probe_walk(){
    let edge=|pkg:&str,kind:&str| Dependency{identity:u32::MAX,name:pkg.into(),pkg:pkg.into(),
        dep_kinds:vec![Kind{kind:Some(kind.into()),target:None}]};
    let node=|id:&str,deps|Node{identity:u32::MAX,id:id.into(),deps,features:vec![]};
    let rows=[node("pkg", vec![edge("missing","dev"), edge("b","normal"), edge("a","build")]),
              node("a",vec![edge("pkg","normal")]), node("b",vec![])];
    let graph=CatalogueGraph::new(&rows);
    assert_eq!(graph.walk("pkg").unwrap(),vec![("pkg",true),("a",true),("b",true)]);
    assert_eq!(graph.walk("absent").unwrap(),vec![("absent",false)]);
    let rows=[node("pkg",vec![edge("missing","normal"),edge("a","normal")]),node("a",vec![])];
    assert_eq!(CatalogueGraph::new(&rows).walk("pkg").unwrap(),
        vec![("pkg",true),("a",true),("missing",false)]);
}

#[test]
fn at_ci_probe_output() {
    let args = strings(&["  visible  "]);
    let result = run_recipe_command(&root(), Command::new("/bin/echo"), "/bin/echo", &args);
    assert_eq!(result.unwrap(), "visible");
}

#[test]
fn at_ci_probe_batch(){
    // Compare with the unchanged flag helpers from catalogue.rs.
    // Like load_recipes, finish every package lookup before targets.
    let mut seed=0x421ae337u32;
    for n in 0..2048 {
        let mut recipes=Vec::new();
        for i in 0..n%8 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut row=strings(&["cargo","--"]);
            if seed%13!=0 {row.extend(strings(&["-p",["z","a","", "a b", "é","--target"][(seed as usize>>5)%6]]));}
            if seed%7!=0 {row.extend(strings(&["--target",["dev","release","δοκιμή"][(seed as usize>>10)%3]]));}
            if i%3==0 {row.extend(strings(&["--target-dir","empty path","-p","duplicate"]));}
            if i%2==0 {row.push("--target".into());}
            recipes.push(row);
        }
        let expected=recipes.iter().map(|r|package(r)).collect::<Result<BTreeSet<_>>>()
            .and_then(|p|recipes.iter().map(|r|recipe_target(r)).collect::<Result<BTreeSet<_>>>().map(|t|(p,t)));
        let actual=Batch::encode(&recipes,true);
        match (expected,actual) {
            (Err(want),Err(got))=>assert_eq!(want.to_string(),got.to_string()),
            (Ok((p,t)),Ok(batch))=>{
                assert_eq!(batch.members(),(p.into_iter().collect(),t.into_iter().collect()));
                for (i,row) in recipes.iter().enumerate(){
                    assert_eq!(&batch.command(i),row);
                    let from_batch=archive_from_parts(&root(),batch.field(i,0).unwrap(),
                        batch.field(i,1).unwrap(),batch.field(i,2));
                    assert_eq!(from_batch.map_err(|e|e.to_string()),archive_path(&root(),row).map_err(|e|e.to_string()));
                    for (k,name) in ["-p","--target","--target-dir"].iter().enumerate(){
                        assert_eq!(batch.field(i,k),flag(row,name));
                    }
                }
            }
            _=>panic!("recipe batch disagrees at {n}"),
        }
    }
    let direct=Batch::encode(&[strings(&["--manifest-path","x"])],false).unwrap();
    assert_eq!(direct.command(0),["--manifest-path","x"]);
    assert_eq!(direct.members(),(vec![],vec![]));
}

#[test]
fn at_ci_probe_discovery(){
    let mut job=Discovery::open(None);
    assert!(!job.bypassed());
    job.refuse("first");
    job.refuse("second");
    assert!(job.bypassed());
    let (row,reason)=job.seal(true).unwrap();
    assert_eq!(reason,Some("first"));
    assert_eq!((row[0].common,row[0].host_library_directory),(1,0));
    let mut early=Discovery::open(Some("settings"));
    early.refuse("later");
    let (row,reason)=early.seal(false).unwrap();
    assert_eq!(reason,Some("settings"));
    assert_eq!((row[0].common,row[0].host_library_directory),(0,u32::MAX));
    assert!(Discovery::open(None).seal(false).is_err());

    let snapshot=RefCell::new(Snapshot::default());
    let manifest=root().join("Cargo.toml");
    let count=std::cell::Cell::new(0);
    let provider=|p:&Path|{
        assert_eq!(p,manifest);
        assert_eq!(snapshot.borrow().watched(),1);
        count.set(count.get()+1);
        Ok(vec![1u8,2])
    };
    for _ in 0..2 {
        assert_eq!(read_input(&snapshot,&manifest,false,&provider).unwrap(),Some(vec![1,2]));
    }
    assert_eq!(count.get(),2);
    let missing=root().join(".at_ci_absent_probe");
    let absent=|_:&Path|Err(io::Error::from(io::ErrorKind::NotFound));
    assert_eq!(read_input(&snapshot,&missing,true,&absent).unwrap(),None);
    assert_eq!(read_input(&snapshot,&missing,false,&absent).unwrap_err().kind(),io::ErrorKind::NotFound);
    let denied=|_:&Path|Err(io::Error::from(io::ErrorKind::PermissionDenied));
    assert_eq!(read_input(&snapshot,&missing,true,&denied).unwrap_err().kind(),io::ErrorKind::PermissionDenied);
    let mut snapshot=snapshot.into_inner();
    assert_eq!(snapshot.watched(),2);
    snapshot.set_listing((vec!["one".into()],"files".into()));
    assert_eq!(snapshot.listings[snapshot.row[0].listing as usize].1,"files");
}

#[test]
fn at_ci_probe_payload(){
    let mut metadata:Metadata=serde_json::from_str(r#"{
        "packages":[{"id":"reg","name":"a","version":"1","source":"registry","manifest_path":"reg","targets":[]},
            {"id":"local","name":"a","version":"1","source":null,"manifest_path":"here",
             "targets":[{"kind":["bin"],"src_path":"bin"},{"kind":["lib"],"src_path":"lib"}]}],
        "resolve":{"nodes":[{"id":"local","features":["z","é","z","a"],"deps":[
           {"name":"alias","pkg":"reg","dep_kinds":[{"kind":"dev","target":null},{"kind":null,"target":null}]},
           {"name":"unused","pkg":"reg","dep_kinds":[]}]},
           {"id":"local","features":[],"deps":[]}]},
        "workspace_members":["local"]}"#).unwrap();
    let (slots,last)=project(&mut metadata,&["a","missing"]).unwrap();
    assert_eq!(slots,[1,u32::MAX]);
    assert_eq!(last,[1,1]);
    assert_eq!(metadata.packages[1].class,3);
    assert_eq!(metadata.packages[1].targets.len(),1);
    let n=&metadata.resolve.nodes[0];
    assert_eq!(n.identity,1);
    assert_eq!(n.deps[0].identity,0);
    assert_eq!(n.features,["a","z","é"]);
    assert_eq!(n.deps.len(),1);
    assert_eq!(n.deps[0].dep_kinds.len(),1);
    assert!(normalized_path(Path::new("no-input-x"),Path::new("no-input-y")));
    let mut covered=Covered::default();
    let p=Path::new("p");
    covered.add(p,Path::new("a"));
    covered.add(p,Path::new("b"));
    covered.add(p,Path::new("a"));
    assert_eq!(covered.query(p,&["b".into()],true),4294967298);
    assert_eq!(covered.query(p,&["b".into()],false),2);
    let old=Libraries::order(1,vec!["z".into(),"a".into()],None).unwrap().unwrap();
    assert_eq!(old,[PathBuf::from("a"),PathBuf::from("z")]);
    assert!(Libraries::order(1,vec!["z".into(),"x".into()],Some(&old)).unwrap().is_none());
    let mut reasons=Reasons::default();
    reasons.push(Some("initial"));
    reasons.push(Some("late"));
    assert_eq!(reasons.first(),Some("initial"));
    assert!(Discovery::published(reasons.row(true),reasons.first()).bypassed());
    assert!(ci::at_catalogue_recent(true,false,false,9,10).unwrap());
    assert_eq!(capture(4,&[1;11],&[2;4]).unwrap().len(),16);
}

#[test]
fn at_ci_probe_outcomes(){
    let mut rows=[ci::AtRecipeOutcome::default();3];
    for (i,(hit,local,store,verify)) in [(true,false,true,1),(false,true,true,1),(false,false,true,2)].into_iter().enumerate(){
        assert_eq!(ci::at_catalogue_audit(i as u32,hit,local,store,&mut rows[i..=i]).unwrap(),verify);
    }
    let mut totals=[ci::AtCatalogueTotals::default()];
    assert!(ci::at_catalogue_totals(false,3,&rows,&[1,1,2],&mut totals).unwrap());
    let t=totals[0];
    assert_eq!((t.entries,t.hits,t.private),(3,1,1));
    assert!(!ci::at_catalogue_totals(false,3,&rows,&[2,1,1],&mut totals).unwrap());
}

#[test]
fn at_ci_probe_host(){
    let artifact=|name:&str,exe:&str,files:&[&str]|serde_json::json!({
        "reason":"compiler-artifact","target":{"name":name},"executable":exe,"filenames":files
    }).to_string();
    let rows=[
        format!("bad\n{}\n{}",artifact("input-check","first",&[]),artifact("input-check","second",&[])),
        format!("{}\n{}",artifact("exact_apple_session","old",&["old.a"]),artifact("exact_apple_session","exe",&["q","a.a","later.a"])),
        artifact("exact_apple_development","not-an-archive.a",&["d.a"]),
    ];
    let r=host_artifacts(&rows).unwrap();
    assert_eq!((r.check,r.session,r.development),("first".into(),"a.a".into(),"d.a".into()));
    assert_eq!(host_artifacts(&rows[..2]).unwrap_err().to_string(),"expected Cargo records of the three host recipes");
    for target in ["arm-apple-darwin","aarch64-apple-ios"] {
        for directory in ["x","a/","a b","a'b","a\"b","z\nline"] {
            let mut args=strings(&["rustc","--target",target,"--target-dir",directory,"--","-v"]);
            let wrapper=DeviceWrapper{path:"a b/wrapper".into(),digest:"key".into()};
            let command=archive_command(&mut args,&wrapper,"key").unwrap();
            assert_eq!(args[6],format!("build.build-dir={}",toml::Value::String(format!("{directory}/inputs-key"))));
            assert_eq!(args[8],format!("build.rustc-wrapper={}",toml::Value::String("a b/wrapper".into())));
            assert_eq!(args[9],"--");
            assert_eq!(command.get_args().count(),if cfg!(target_os="macos") && target.ends_with("-apple-darwin"){2}else{0});
        }
    }
}

#[test]
fn at_ci_probe_storage(){
    let paths:Vec<_>=["b","a/","a","a/c"].into_iter().map(PathBuf::from).collect();
    assert_eq!(shared_paths(&paths,false),[paths[1].clone(),paths[3].clone(),paths[0].clone()]);
    assert_eq!(shared_paths(&paths,true),paths);
    assert_eq!(loader_list(&paths,&[1,0,1,1],0),[paths[0].clone(),paths[2].clone(),paths[3].clone()]);
    assert_eq!(nearest(&[Path::new("a"),Path::new("a/c")],Path::new("a/c/x")),Path::new("a/c"));
    let map=SourceMap::new(&paths[..2],&paths[2..]);
    assert_eq!(map.flags,[3,2,1]);
    assert_eq!(map.roots().collect::<Vec<_>>(),[&paths[1],&paths[0]]);
    let workspace=root().canonicalize().unwrap();
    let manifest=workspace.join("Cargo.toml");
    assert!(exempt_hit(std::slice::from_ref(&workspace),&manifest));
    assert!(!exempt_hit(std::slice::from_ref(&workspace),&workspace.join(".at_ci_absent_probe")));
    let mut snapshot=Snapshot::default();
    snapshot.watch(&manifest).unwrap();
    snapshot.watch(&workspace.join("Cargo.lock")).unwrap();
    snapshot.watch(&workspace.join(".at_ci_absent_probe")).unwrap();
    let files=snapshot.files.common(&manifest,false);
    assert_eq!(files.len(),1);
    assert!(snapshot.files.common_hit(&files,&workspace.join("Cargo.lock")));
    assert!(!snapshot.files.common_hit(&files,&manifest));
    let listing="a/Cargo.toml\0x\0Cargo.toml\0a/Cargo.toml";
    assert_eq!(manifest_paths(&workspace,listing),[manifest,workspace.join("a/Cargo.toml")]);
    snapshot.set_listing((vec!["a".into()],listing.into()));
    let saved=&snapshot.listings[0].2;
    check_listing(listing,listing,listing,1,saved).unwrap();
    assert!(check_listing(listing,listing,"",1,saved).unwrap_err().to_string().contains("manifest list"));
    assert!(check_listing(listing,listing,"Cargo.toml\0a/Cargo.toml",1,saved).unwrap_err().to_string().contains("source list"));
    let blank=Inputs::default();
    assert!(blank.published_wrapper().is_empty());
    assert_eq!(blank.digests.get(blank.job[0].common),&[0;32]);
    let mut data=ByteLoan::<0>::new(b"first");
    data.append(b"second");
    assert_eq!(data.get(0),b"first");
    assert_eq!(data.get(1),b"second");
    drop(data);
    let (route,call)=begin_metadata(45,7,true,false).unwrap();
    assert_eq!(route,3);
    assert_eq!(finish_metadata(call,45,0,7,Err("recorded".into())).err().unwrap().to_string(),"recorded");
    let k=ci::AtLockIdentity{name:1,version:2,source:0,record:0};
    assert_eq!(lock_slots(&[k,k],1).unwrap(),[0]);
    assert!(lock_slots(&[k,k],2).unwrap_err().to_string().contains("repeats"));
    assert_eq!(digest_slots(&[("a".into(),[5;32]),("b".into(),[4;32])],["b","c","a"]),[Some([4;32]),None,Some([5;32])]);
}

#[test]
fn at_ci_probe_projection(){
    assert_eq!(LockProjection::growth(0),1);
    assert_eq!(LockProjection::growth(0x7fff_ffff),0xffff_fffe);
    assert_eq!(LockProjection::growth(0x8000_0000),0xffff_ffff);
    assert_eq!(LockProjection::growth(0xffff_ffff),0xffff_ffff);
    // Only the oracle uses toml::to_string. Compare the exact bytes
    // before hashing, including the real workspace and every package.
    let full=fs::read(root().join("Cargo.lock")).unwrap();
    for raw in [full.as_slice(),b"package=[]\n[patch]\nunused=[]\n",
                b"package=[{name='b',version='2',dependencies=['a']},{name='a',version='1',source='reg',checksum='test'}]\nversion=3\npatch={unused=1,keep=2}\n",
                b"[[package]]\nname=\"e\\u0301\"\nversion='1'\nsource=''\n[package.meta]\nkeep=true\n"] {
        let projection=LockProjection::parse(raw).unwrap();
        assert_eq!(projection.status,0);
        let mut table:toml::Table=std::str::from_utf8(raw).unwrap().parse().unwrap();
        let packages=table.remove("package").unwrap();
        if let Some(toml::Value::Table(patch))=table.get_mut("patch"){
            patch.remove("unused");
            if patch.is_empty(){table.remove("patch");}
        }
        assert_eq!(projection.common(),toml::to_string(&table).unwrap().as_bytes());
        let packages=packages.as_array().unwrap();
        assert_eq!(projection.records().count(),packages.len());
        for ((name,version,source,doc),package) in projection.records().zip(packages){
            let mut row=package.as_table().unwrap().clone();
            row.remove("dependencies");
            assert_eq!(name,row["name"].as_str().unwrap());
            assert_eq!(version,row["version"].as_str().unwrap());
            assert_eq!(source,row.get("source").map(|v|v.as_str().unwrap()).unwrap_or(""));
            assert_eq!(doc,toml::to_string(&row).unwrap().as_bytes(),"{name}");
        }
    }
    let empty=Metadata{packages:vec![],resolve:Resolve{nodes:vec![]},workspace_members:Default::default()};
    for (raw,msg) in [
        ("package=1","lacks its package records"),("package=[false]","invalid Cargo.lock package"),
        ("package=[{}]","valid name"),("package=[{name='a'}]","valid version"),
        ("package=[{name='a',version='b',source=0}]","valid source"),
        ("package=[{name='a',version='b'},{name='a',version='b',source=''},1]","repeats a package identity"),
        ("package=[","read archive Cargo.lock: ")
    ]{
        let err=locked_packages(&root(),raw.as_bytes(),&empty,&Default::default()).unwrap_err();
        assert!(err.to_string().contains(msg),"{raw} {err}");
    }
}

#[test]
fn at_ci_probe_manifest(){
    let raw=fs::read(root().join("Cargo.toml")).unwrap();
    for bytes in [raw.as_slice(),b"",b"[workspace]\nmembers=['a']\nresolver='3'\n",
                  b"workspace.exclude=['excluded']\n", b"[package]\nname='demo'\n", b"\xff",b"abc\xe2\x82"] {
        assert_eq!(root_manifest_input(bytes).map_err(|e|e.to_string()),
                   reference_manifest(bytes).map_err(|e|e.to_string()));
    }
}
