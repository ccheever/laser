mod cli_k {pub mod metadata {include!("abi/metadata.rs");}}
include!("metadata.rs");
fn check(src:&[u8]) {
    let want=serde_json::from_slice::<serde_json::Value>(src).ok().map(|v|(
        v["name"].as_str().map(String::from),v["version"].as_str().map(String::from),
        v["private"]==serde_json::Value::Bool(true)));
    match std::str::from_utf8(src) {
        Ok(raw)=>assert_eq!(want,import_metadata(raw),"{raw:?}"),
        Err(_)=>{
            let mut dst=vec![0;src.len()];
            let n=cli_k::metadata::cli_import_metadata(src,&mut dst,&mut [0;5]).unwrap();
            assert_eq!(n,-2,"{src:?}");
            assert!(want.is_none());
        }
    }
}
fn main(){
    let samples=std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut seed=137u64;
    let mut next=|n:usize|{
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed>>32) as usize%n
    };
    let keys=[r#""name""#,r#""version""#,r#""private""#,r#""na\u006de""#,r#""priv\u0061te""#,r#""key""#,r#""""#];
    let values=[r#""member""#,r#""""#,r#""é""#,r#""\ud800\ude03""#,r#""\udc00""#,r#""\n\t\u0000""#,
        "null","true","false","0","12.5e-7","1e999","[]","{}",r#"{"name":"x"}"#,r#"[{"name":1}]"#,"\ntrue\r\n"];
    for i in 0..samples{
        let mut src=String::from("{");
        for j in 0..next(7) {
            if j!=0 {src.push(',')}
            src.push_str(keys[next(keys.len())]);
            src.push_str(": ");
            src.push_str(values[next(values.len())]);
        }
        src.push('}');
        let mut raw=src.into_bytes();
        match i {
            0..=255=>raw=[b"{\"name\":\"".as_slice(),&[i as u8],b"\"}"].concat(),
            256..=386=>raw=[vec![91;i-256],raw,vec![93;i-256]].concat(),
            _=>match next(8) {
                0=>{let j=next(raw.len());raw[j]=next(256) as u8;},
                1=>{raw.truncate(next(raw.len()));},
                2=>raw.extend_from_slice(b"{}"),
                _=>()
            }
        }
        check(&raw);
    }
    println!("{samples} manifests");
}
