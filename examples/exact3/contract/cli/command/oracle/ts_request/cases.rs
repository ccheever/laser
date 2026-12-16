#[path="abi/ts_request.rs"]
mod k;
use serde_json::json;

fn compare(dir:&str, types:&str, dep:Option<&str>, dev:bool, skip:bool,
           names:&[&str], blocked:&[u32], fixed:bool) {
    let raw=names.concat();
    let mut len=0;
    let ends:Vec<u32>=names.iter().map(|s|{len+=s.len() as u32;len}).collect();
    let sources:Vec<_>=names.iter().copied().filter(|name|
        !exact_plan::host_owned_source(name) && !blocked.iter().any(|&i|names[i as usize]==*name)).collect();
    let expected=serde_json::to_vec(&json!({
        "app_dir":std::path::Path::new(dir),
        "contract_dts":types,
        "sources":sources,
        "dep_root":dep,
        "dev":dev,
        "skip_typecheck":skip,
    })).unwrap();
    let mut actual=vec![0;expected.len()];
    let n=k::cli_command_ts_request(dir.as_bytes(),types.as_bytes(),dep.unwrap_or_default().as_bytes(),
        raw.as_bytes(),&ends,blocked,dep.is_some(),dev,skip,&mut actual).unwrap();
    assert_eq!((n,&actual),(expected.len() as i64,&expected),"{dir:?} {types:?} {dep:?} {dev} {skip} {names:?} {blocked:?}");
    if fixed { println!("{}",json!([dir,types,dep,dev,skip,raw,ends,blocked,String::from_utf8(expected).unwrap()])); }
}

fn main() {
    let Some(count)=std::env::args().nth(1) else {
        compare(".","",None,false,false,&[],&[],true);
        compare("δ","\"\t\0\n",Some(""),true,true,&["a","x","a","b"],&[2],true);
        compare("/","\\",Some("deps"),true,false,&["x","x","", "exactAccount","exactViewport","y"],&[5],true);
        compare("\u{1}","\r\u{c}\u{8}",None,false,true,&["","\0","👋"],&[],true);
        compare("q","q",Some("根"),false,false,&["first","same","last","same"],&[0,1,2],true);
        return;
    };
    let mut seed=0x94d04039u64;
    let mut pick=|n:usize| {seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1); (seed>>32) as usize%n};
    let mut words=vec!["","a","a","b","ø","👋","\u{1}","a\nb","\0","\"","\\","{[]}", "exactAccount","exactSignIn","exactSignOut","exactAccount "];
    words.extend_from_slice(exact_plan::RUNNER_OWNED_SOURCES);
    let count=count.parse::<usize>().unwrap();
    for i in 0..count {
        let mut names=Vec::new();
        let mut blocked=Vec::new();
        for j in 0..pick(8) {
            names.push(words[pick(words.len())]);
            if pick(3)==0 {blocked.push(j as u32);}
        }
        let mut random=String::new();
        for _ in 0..pick(6) {random.push(char::from_u32(pick(256) as u32).unwrap());}
        if i==0 {random.push_str(&"a".repeat(65536));}
        let dir=words[pick(words.len())];
        let dep=if pick(2)==1 {Some(words[pick(words.len())])} else {None};
        compare(dir,&random,dep,pick(2)==1,pick(2)==1,&names,&blocked,false);
    }
    println!("{count} matched");
}
