#[test]
fn harvest_emitters(){
    use crate::{record,emit,frame,json};
    for (worlds,canvas,names,surface) in [
        (false,false,vec![],None),(false,true,vec![],None),(true,false,vec![],Some("arena")),(true,true,vec![],None),(true,false,vec!["arena"],None),(true,true,vec!["arena","é",""],Some("é\n\"\t")),(true,false,vec![],Some(""))
    ]{
        let contacts:Vec<String>=names.iter().map(|s|s.to_string()).collect();
        for view in [true,false] {
            let mut text=String::new();
            if view{
                emit_view_hooks(&mut text,&swift_hooks::SwiftHooks{worlds,canvas,world_surface:surface.map(str::to_owned),contact_surfaces:contacts.clone()});
            }else{
                emit_swift_hooks(&mut text,worlds,surface,&contacts);
            }
            emit("hooks",json!([view,canvas,worlds,surface.is_some(),surface.unwrap_or_default(),frame(&contacts)]),text.into_bytes(),false);
        }
    }
    let declared=BTreeMap::from([("arena".into(),"game".into()),("garden".into(),"game".into())]);
    for names in [json!([]),json!(["arena"]),json!(["unlisted"]),json!(["arena","arena"]),json!("arena"),json!([1]),json!(["garden","arena"]),json!([{}]),json!(null)]{
        let m=json!({"apple":{"twoFingerWorlds":names}});
        record("contacts",json!([m.to_string(),frame(declared.keys())]),&contact_surfaces(&m,&declared),|v|frame(v));
    }
    record("contacts",json!(["{}",frame(declared.keys())]),&contact_surfaces(&json!({}),&declared),|v|frame(v));
    for selected in [true,false]{
        let empty=BTreeMap::new();
        for captured in [true,false]{
            for two in [true,false]{
                let mut b=String::new();
                let mut paths=vec![];
                attach(Path::new(""),if selected{&declared}else{&empty},captured,two,&mut b,&mut paths);
                let mut fields=vec![];
                if !b.is_empty(){fields.push(b);}
                fields.extend(paths.iter().map(|p|p.display().to_string()));
                emit("attach",json!([selected,captured,two]),frame(fields),false);
            }
        }
    }
    for (name,pkg) in [("a \"b\"","pkg-x"),("world","9lives"),("world","chronobounce"),("world","exact-game-greybox"),("world","exact-game-plant-life"),("garden","exact-game-plant-life"),("world","overflow-world"),("world","custom-world"),("😀\u{301}","_p0"),("",""),("x","a.b"),("x","-abc") ]{
        for mask in 0..4 {
            let w=BTreeMap::from([(name.to_string(),pkg.to_string())]);
            let mut shader=BTreeMap::new();
            let mut asset=BTreeMap::new();
            let mut fields=vec![name.as_bytes().to_vec(),pkg.as_bytes().to_vec()];
            for (i,map,suffix) in [(1,&mut shader,"shaders"),(2,&mut asset,"assets")] {
                if mask&i!=0 {
                    let file=format!("world-0.{suffix}");
                    map.insert(name.to_owned(),file.clone());
                    fields.push([&[1u8][..],file.as_bytes()].concat());
                }else{fields.push(vec![0]);}
            }
            record("source",json!([frame(fields)]),&table_source_with_shaders(&w,&shader,&asset),|v|v.as_bytes().to_vec());
        }
    }
    for name in ["aarch64-apple-ios","aarch64-apple-ios-sim","aarch64-apple-darwin","x86_64-apple-darwin","bad"] {
        let answer=darwin_platform(name).map_or_else(Vec::new,|(a,b,c,d)|frame([a,b,c,d]));
        emit("platform",json!([name]),answer,false);
    }
    let args=ld_r_args(Path::new("/tmp/libw.a"),Path::new("/tmp/world.o"),"arm64","ios-simulator","16.0","18.0");
    emit("ld",json!(["/tmp/libw.a","/tmp/world.o","arm64","ios-simulator","16.0","18.0"]),frame(args),false);
}
#[test]
fn harvest_tables(){
    use crate::{emit,frame,json,record};
    for (doc,pkg) in [
        ("[package]\nname='custom-world'","custom-world"),
        ("[dependencies]\npkg={path='../one'}\n[patch.crates-io]\nother={path='../data', version='0.1.0'}","pkg"),
        ("[dependencies]\npkg={path='/fixed'}","pkg"),
        ("[dependencies]\npkg={path='.'}","exact-apple-world"),
        ("",TABLE_PACKAGE),("","not-listed")
    ]{
        let tmp=tempfile::tempdir().unwrap();
        let root=tmp.path();
        let app=root.join("app");
        fs::create_dir(&app).unwrap();
        fs::write(app.join("Cargo.toml"),doc).unwrap();
        let worlds=BTreeMap::from([("world".to_owned(),pkg.to_owned())]);
        let result=table_crate_with_dirs(root,&app,&worlds,root);
        let stable=|s:&str|s.replace(root.to_str().unwrap(),"/base");
        if let Ok((path,dirs))=&result{
            let dir=stable(dirs["world"].to_str().unwrap());
            emit("resolve",json!([doc,"/base/app","/base/app","world",pkg,0]),[&[0][..],dir.as_bytes()].concat(),false);
            let args=json!([doc,"/base/app","/base/apple/world",frame([pkg,&dir])]);
            emit("table",args,stable(&fs::read_to_string(path).unwrap()).into_bytes(),false);
        }else{
            let stage=if pkg=="not-listed"{3}else{0};
            emit("resolve",json!([doc,"/base/app","/base/app","world",pkg,stage]),stable(&result.unwrap_err().to_string()).into_bytes(),true);
        }
    }
    for (i,s) in [header(),session_bridge_header(),contact_header(),include_str!("../../../world/include/exact_world_snapshot.h")].iter().enumerate(){
        emit("header",json!([i]),s.as_bytes().to_vec(),false);
    }
}
