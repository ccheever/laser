use super::*;
use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt,OsStringExt};
struct Directory(PathBuf);
impl Directory { fn path(&self)->&Path {&self.0} }
// GUARD
impl Guard {
// INPUTS
// ENVIRONMENT
}
fn fixture(x:u32,blank:bool)->Guard{
    let bit=|i:u32|x&(1u32<<i)!=0;
    Guard{
        directory:Directory(if blank {"".into()}else if bit(10){"/tmp/☃/".into()}else{"a/b".into()}),
        path:if blank {OsString::new()}else{OsString::from_vec(vec![b'a',b':',255])},
        declared:bit(0),test_threads:if bit(1){usize::MAX}else{x as usize},
        root:if blank {PathBuf::new()}else{format!("/r{x}").into()},
        target:bit(2).then(||"local".into()),inherited_target:bit(3).then(||"shared".into()),
        tools:bit(4).then(||"{}".into()),shared_build_directory:bit(5),native_cache:bit(6),
        device_recipe:bit(7),carrier_cache:bit(8),prebuilt:if bit(9){vec!["a".into(),"b".into()]}else{vec![]},
        publishes:bit(11).then(||"".into()),shared_products:if bit(12){vec!["one".into(),"".into(),"🦀".into()]}else{vec![]},
        simulator:bit(13),simctl_trace:bit(14).then(||"trace".into()),reaped:bit(15),
        #[cfg(debug_assertions)]
        audit:PathBuf::new(),
    }
}
fn expected(g:&Guard,groups:bool,private:bool)->BTreeMap<String,Option<Vec<u8>>>{
    let mut c=Command::new("");
    g.environment(&mut c,groups,private);
    c.get_envs().map(|(k,v)|(k.to_str().unwrap().to_string(),v.map(|v|v.as_bytes().to_vec()))).collect()
}
pub fn length()->usize{
    expected(&fixture(0,true),false,false).into_iter().map(|(k,v)|8+k.len()+v.unwrap_or_default().len()).sum()
}
pub fn check(x:u32,out:&mut std::fs::File,save:bool) {
    let g=fixture(x,false);
    let (text,w)=g.artifact_inputs();
    let groups=x&65536!=0;
    let private=x&131072!=0;
    let want=expected(&g,groups,private);
    let mut dst=[0;2048];
    let n=lo_artifacts_environment(&text,&w,groups,private,&mut dst).unwrap() as usize;
    let mut src=&dst[..n];
    let mut got=BTreeMap::new();
    while !src.is_empty(){
        let k=u32::from_le_bytes(src[..4].try_into().unwrap()) as usize;
        let key=std::str::from_utf8(&src[4..4+k]).unwrap().to_string();
        let v=u32::from_le_bytes(src[4+k..8+k].try_into().unwrap());
        src=&src[8+k..];
        let value=if v==u32::MAX{None}else{let (val,next)=src.split_at(v as usize);src=next;Some(val.to_vec())};
        got.insert(key,value);
    }
    assert_eq!(got,want);
    if save {
        let spans=w.map(|v|v.to_string());
        writeln!(out,"{}",serde_json::json!([text,spans,groups,private,want])).unwrap();
    }
}
