mod sdk {
    type Result<T>=std::result::Result<T,String>;
    thread_local!{pub static VERSION:std::cell::RefCell<String>=Default::default();}
    fn run(name:&str,_:&[String])->Result<String>{
        Ok(if name=="xcodebuild"{VERSION.with(|v|v.borrow().clone())}else{String::new()})
    }
    fn strings(args:&[&str])->Vec<String>{args.iter().map(|s|s.to_string()).collect()}
    include!("sdk_reference.rs");
    pub fn expected(raw:&str)->Vec<u8>{
        VERSION.with(|v|v.replace(raw.into()));
        let s=detect_sdk_metadata(true).unwrap();
        format!("{}\0{}",s.xcode,s.xcode_build).into_bytes()
    }
}

mod ledger {include!("link.rs");}
mod hooks {
    use std::path::{Path,PathBuf};
    fn root()->PathBuf{"directory".into()}
    fn strings(a:&[&str])->Vec<String>{a.iter().map(|s|s.to_string()).collect()}
    include!("observe.rs");
    pub fn run(sim:bool,app:&str,path:&str)->u32{
        let mut args=vec![];
        status_observation(sim,app,&root().join(path),&mut vec![],&mut args);
        args.len() as u32/2
    }
}

fn generated_pack(i:u64,v:u64)->bool {
    let c=char::from_u32((v%0x110000)as u32).unwrap_or('\u{200d}');
    let mut text=format!("{v:040X}");
    if i%3!=0 {text.replace_range(0..1,&format!("{c}{}",(i as u8) as char))}
    if i==1 {text="\"\\\0\t\n\r\x01\u{7f}\u{200d}☂\u{10ffff}".into()}
    let expect=sdk::reference_commit(&text);
    let mut normalized=[0;40];
    let result=k::at_prebuilt_commit(text.as_bytes(),&mut normalized).unwrap();
    let invalid=expect.is_err();
    match expect {
        Ok(s)=>{assert_eq!(result,40);assert_eq!(s.as_bytes(),normalized)},
        Err(s)=>{assert_eq!(result,0,"{i} {text:?}");
            let mut d=vec![0;s.len()];
            let size=k::at_prebuilt_commit_error(text.as_bytes(),&mut d).unwrap();
            assert_eq!((size,d),(s.len() as i64,s.into_bytes()),"commit case {i} {text:?}");
            if i<96 {vector("diagnostic",i-1,serde_json::json!([text,sdk::reference_commit(&text).unwrap_err()]));}
        }
    }
    let version=format!("Xcode 9.1\nXcode \u{3000}{}.{c}.+{}..{}\r\nBuild version  {c}{v}\t\n",
        if i%2==0{v}else{v&0xffffffff},v>>32,v%10);
    let expected=sdk::expected(&version);
    let mut d=vec![0;expected.len()];
    let n=k::at_prebuilt_xcode(version.as_bytes(),&mut d).unwrap();
    assert_eq!((n,d),(expected.len() as i64,expected),"xcode {i} {version:?}");
    let app=match i%4{0=>"inert-release-post-removed",1=>"closed-status-",2=>"status-",_=>"test"};
    let path=format!("{}{}",["target/status-observer/","./target//status-observer/","target/../status-observer/","target/status-observerx/","/target/status-observer/"][v as usize%5],v);
    let sim=i%7!=0;
    assert_eq!(k::at_prebuilt_observation(sim,app.as_bytes(),path.as_bytes()).unwrap(),hooks::run(sim,app,&path),"{i} {path}");
    let mut map=format!("# Object files:\n[1] /tmp/{v}{c}.o\n[2] linker synthesized\n# Symbols:\n0\t0x{:x}\t[1] __ZN4test\n1\t1\t[2] label\n",v%4096).into_bytes();
    if i%2==0 {map.insert(v as usize%map.len(),i as u8)}
    if i%5==0 {map.truncate(v as usize%map.len())}
    let total=v%8192;
    let mut expected=vec![];
    match ledger::of_link_map(&map,total) {
        Ok(rows)=>{expected.push(0);expected.extend(serde_json::to_vec_pretty(&rows).unwrap());}
        Err(e)=>{expected.push(1);expected.extend(e.as_bytes())}
    }
    let mut buf=vec![0;expected.len()];
    let n=k::at_prebuilt_ledger(&map,total,&mut buf).unwrap();
    assert_eq!((n,buf),(expected.len() as i64,expected),"ledger {i} {map:?} {total}");
    invalid
}
