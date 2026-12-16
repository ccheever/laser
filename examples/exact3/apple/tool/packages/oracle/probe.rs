use super::{bridge::*,local::Packages,calls};
fn emit(name:&str,mode:u8,s:&[u8],dst:&[u8]){
    use std::io::Write;
    let hex=|b:&[u8]|b.iter().map(|x|format!("{x:02x}")).collect::<String>();
    let mut f=std::fs::OpenOptions::new().append(true).create(true)
        .open(std::env::var("AT_VECTORS").unwrap()).unwrap();
    writeln!(f,"{name}\t{mode:02x}{}\t{}",hex(s),hex(dst)).unwrap();
}

#[test]
fn harvest_packages(){

    for i in 0..8 {
        let mut v=String::new();
        calls::pump(i&1!=0,i&2!=0,i&4!=0,&mut v);
        emit("pump",i,&[],v.as_bytes());
    }
    for (i,s) in [super::NATIVE_VIEW_HOOKS,calls::WORKER,calls::HEADER,calls::HOST,calls::VIEW_ONLY_ACK].iter().enumerate(){
        emit("fragment",i as u8,&[],s.as_bytes());
    }
    let mut seed=1024u32;
    for case in 0..9 {
        let mut p=Packages::default();
        if case==1 || case==2 {
            p.routes.insert("sample".into(),"/p?url=%s".into());
            p.routes.insert("appauth".into(),"/auth/%s".into());
        }
        if case==1 || case==3 { p.callbacks.insert("appauth".into()); }
        if case>=4 {
            for j in 0..case {
                seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
                let k=format!("app{seed}");
                if j%3==1 {p.callbacks.insert(k.clone());}
                p.routes.insert(k,format!("/é/\"{j}/%s"));
            }
        }
        if case==8 {
            p.routes.insert("controls".into(),(0u8..32).map(char::from).collect());
        }
        let data=routes(&p.routes,&p.callbacks);
        let mut schemes=vec![];
        for v in p.url_schemes(){field(&mut schemes,&v);}
        emit("url_schemes",0,&data,&schemes);
        for mac in [false,true] {
            let mut registration=String::new();
            let inline=p.route_source(mac,None).unwrap_or_default();
            let host=p.route_source(mac,Some(&mut registration)).unwrap_or_default();
            let mapper=super::routes::oracle_mapper(&p.routes,&p.callbacks,mac);
            for (i,v) in [mapper,inline,host,registration].iter().enumerate(){
                emit("route_source",2*i as u8+mac as u8,&data,v.as_bytes());
            }
        }
    }
    for count in 0..3 {
        let mut rows=Vec::new();
        for (module,id) in [("LocalOne","one"),("LocalTwo","two")].into_iter().take(count){
            for name in ["read","samples"] {
                rows.push(calls::Operation{key:format!("local/{id}.{name}"),module:module.into(),name:name.into(),grants:if count==2{"\"media.camera\", \"auth.redirect\"".into()}else{String::new()}});
            }
        }
        let commands=if count==0{""}else{"  case \"local/one.order-card.focus\": return (\"local-s3-one-order-card\", \"focus\")\n"};
        let data=operations(&rows,commands);
        for separate in [false,true] {
            let mut v=String::new();
            calls::registry(&rows,commands,separate,&mut v);
            emit("registry",separate.into(),&data,v.as_bytes());
        }
    }
    for mode in 0..6 {
        for bindings in ["","  case \"local/first\": return (FirstModule.self, tag)\n"]{
            emit("attach",mode,bindings.as_bytes(),Packages::oracle_attach(mode,bindings).as_bytes());
        }
    }
    let tmp=tempfile::tempdir().unwrap();
    for suffix in ["","/"]{
        let path=format!("{}{suffix}",tmp.path().display());
        for key in ["ExactModules","Clock",""]{
            let mut flags=vec![];
            let dir=super::reuse::sdk_directory(std::path::Path::new(&path),key,&mut flags).unwrap();
            let mut s=Vec::new();
            field(&mut s,&format!("/work{suffix}"));
            s.extend_from_slice(key.as_bytes());
            emit("sdk_directory",0,&s,dir.to_str().unwrap().replace(tmp.path().to_str().unwrap(),"/work").as_bytes());
        }
    }
    schemas();
    decisions();
    compile_vectors();
    graphs();
    manifests();
    filesystem_vectors();
    for (s,v) in super::reuse::host_vectors(){emit("host",0,&s,&v);}
}

mod fixture {
    include!(concat!(env!("CARGO_MANIFEST_DIR"),"/tests/native_views/fixture.rs"));
}
fn schemas() {
    use exact_module_schema::{local,Target};
    let app=tempfile::tempdir().unwrap();
    let root=app.path();
    fixture::create(root,"macos");
    for (id,stem) in [("local/first","First"),("local/other","Other"),("local/first","First")] {
        let module=format!("Local{stem}");
        let schema=local::load(root,id,Target::Macos).unwrap();
        if !schema.operations.is_empty() && !schema.views[0].events.is_empty() { nested(schema.clone()); recursive(schema.clone()); }
        for target in [Target::Ios,Target::Macos]{
            let names=vec!["media.camera".into(),"auth.redirect".into()];
            let s=super::schema::surface(&schema,id,&module,stem,&names);
            let output=super::local::oracle_surface(&schema,id,module.clone(),stem.into(),target,names);
            emit("resolve",target as u8,&s,&output);
        }
        let bytes=super::schema::schema_bytes(&schema,&module,stem);
        let mut v=String::new();
        super::views::emit(&schema,&module,stem,&mut v);
        emit("views",0,&bytes,v.as_bytes());
        v.clear();
        calls::adapter(&schema,&module,stem,&mut v);
        emit("adapter",0,&bytes,v.as_bytes());
        std::fs::write(root.join("modules/first/module.contract"),"module:\n  async echo(value: bytes) -> bytes\n  stream progress: string latest-value\n  view order-card:\n    prop label: string\n    command focus() once\n").unwrap();
    }
}

include!("extra.rs");
include!("directory_vectors.rs");
include!("compiler_vectors.rs");

fn graphs(){
    for (s,mode,v) in super::sdk::graph_vectors(){
        emit("graph",mode,&s,&v);
    }
}
fn manifests(){
    for (s,v) in super::sdk::manifest_cases(){
        emit("manifest",0,&s,v.as_bytes());
    }
}

fn operations(entries: &[super::calls::Operation], commands: &str) -> Vec<u8> {
    let mut data=vec![];
    field(&mut data, commands);
    for e in entries {
        for v in [&e.key,&e.module,&e.name,&e.grants] { field(&mut data,v); }
    }
    data
}
