// This is a separate input recorder. The eleven integration tests stay
// unchanged. These comparisons stop before app build and simulator launch.
use crate as exact_apple_tool;
use std::{fs,path::Path};
mod fixture {
    include!(concat!(env!("CARGO_MANIFEST_DIR"),"/tests/native_views/fixture.rs"));
}
fn observe(source:&Path,tag:&str,mac:bool) {
    use std::io::Write;
    let app=source.parent().unwrap();
    let plan=contract::compile_path(source).unwrap();
    let p=if mac {super::local::macos(&plan,app)}
          else {super::select(&plan,app,false,false)}.unwrap();
    let mut data=Vec::new();
    writeln!(data,"{:?}",[super::local::has_calls(&plan),super::local::has_views(&plan)]).unwrap();
    writeln!(data,"{:?}",[p.selected(),p.local_views(),p.can_reuse_host(),p.calls,p.views]).unwrap();
    writeln!(data,"{:?} {:?}",p.purposes,p.url_schemes()).unwrap();
    for item in &p.legacy {writeln!(data,"{:?}",item.strip_prefix(app.canonicalize().unwrap()).unwrap()).unwrap();}
    let mut reg=String::new();
    writeln!(data,"{:?}",p.route_source(mac,None)).unwrap();
    writeln!(data,"{:?} {reg}",p.route_source(mac,Some(&mut reg))).unwrap();
    let mut pump=String::new();
    super::calls::pump(p.calls,false,p.views,&mut pump);
    data.extend(pump.as_bytes());
    let dir=std::path::PathBuf::from(std::env::var_os("AT_PLAN_INPUTS").unwrap());
    let file=dir.join(tag);
    if std::env::var_os("AT_PLAN_REFERENCE").is_some(){
        fs::write(file,data).unwrap();
    }else{
        let expected=fs::read(&file).unwrap();
        assert!(expected==data,"{tag} first difference at {:?}",expected.iter().zip(&data).position(|(a,b)|a!=b));
        fs::write(file.with_extension("linked"),data).unwrap();
    }
}
fn run_native_panel(path:&Path,fixture:&str)->crate::Result<()>{
    observe(path,fixture,false);
    Ok(())
}
LEGACY_INPUTS
#[test]
fn compare_fixture_plans(){
    LEGACY_CALLS
    observe(&crate::root().join("apps/shop/app.contract"),"shop",false);
    for host in ["ios","macos"] {
        for (label,build) in [("panels",fixture::create as fn(&Path,&str)),
                               ("document",fixture::document),("protocol",fixture::cold_route)] {
            let app=tempfile::tempdir().unwrap();
            build(app.path(),host);
            observe(&app.path().join("app.contract"),&format!("{host}-{label}"),host=="macos");
        }
    }
}
