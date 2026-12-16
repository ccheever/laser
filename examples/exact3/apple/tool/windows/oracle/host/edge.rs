mod k {include!("abi/host.rs");}
use std::fs;
fn runtime(s:&[u8])->i32{
    let value=serde_json::from_slice::<serde_json::Value>(s);
    let selected=value.as_ref().map_err(|_|-1).and_then(|v|v["runtimes"].as_array().ok_or(-2)).and_then(|r|choose(r).ok_or(-3));
    let mut text=vec![0;s.len()];
    let mut spans=[0;4];
    let status=k::at_windows_edge_runtime(s,&mut text,&mut spans).unwrap_or_else(|e|panic!("{e:?} {s:?}"));
    assert_eq!(status,selected.as_ref().err().copied().unwrap_or(0),"{s:?}");
    if let Ok((_,_,id,device))=selected{
        let [a,b,c,d]=spans.map(|n|n as usize);
        assert_eq!(&text[a..b],id.as_bytes(),"{s:?}");
        assert_eq!(&text[c..d],device.as_bytes(),"{s:?}")
    }
    status
}
fn replace(s:&str,negative:bool)->Vec<u8>{
    let mut data=vec![0;s.len()];
    let n=k::at_windows_edge_source(s.as_bytes(),negative,&mut data).unwrap();
    let expected=if negative{broken(s)}else{s.replacen("@main\n","",1)};
    if negative&&expected==s{assert_eq!(n,-2,"{s:?}");return vec![]}
    assert_eq!(n as usize,expected.len(),"{s:?}");
    data.truncate(n as usize);
    assert_eq!(data,expected.as_bytes(),"{s:?}");
    data
}
fn main(){
    if std::env::args().nth(1).unwrap()=="products" {
        let bytes:Vec<_>=std::env::args().skip(2).map(|arg|fs::read(arg).unwrap()).collect();
        assert_eq!(bytes.len(),4);
        for (i,pair) in bytes.chunks_exact(2).enumerate(){
            assert!(k::at_windows_edge_symbols(i==1,&pair[0],&pair[1]).unwrap());
        }
        return
    }
    for (src,dst,flag) in [("App.swift","AppNoMain.swift",false),("ScrollEdgeHost.swift","BrokenScrollEdgeHost.swift",true)]{
        let bytes=replace(&fs::read_to_string(src).unwrap(),flag);
        assert!(!bytes.is_empty());
        fs::write(dst,bytes).unwrap();
    }
    let mut seed=0x1379ad38u32;
    let mut success=0;
    let mut count=0;
    for i in 0..std::env::args().nth(1).unwrap().parse::<usize>().unwrap(){
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let pick=|off:u32,n:u32|((seed>>off)%n) as usize;
        let major=["25","26","28","+27","4294967295","4294967296","026","","+","-27","0\n","28x"][pick(1,12)];
        let extra=["-2","","-2-x","-","-2-"][pick(5,5)];
        let prefix=if seed&128==0{"com.apple.CoreSimulator.SimRuntime.iOS-"}else{"other"};
        let phone=["iPhone15","iPad","iPhone","preiPhone123","i\\u0050hone",""][pick(9,6)];
        let flag=["true","true","false","null","1","\"true\""][pick(13,6)];
        let mut data=format!(r#"{{"runtimes":[{{"isAvailable":{flag},"identifier":"{prefix}{major}{extra}","supportedDeviceTypes":[null,{{"identifier":"{phone}"}}]}}"#);
        if seed&1!=0 {data.push_str(r#",{"identifier":"com.apple.CoreSimulator.SimRuntime.iOS-26-1","supportedDeviceTypes":[{"identifier":"iPhoneB"}],"isAvailable":true}"#)}
        data.push_str("]}");
        let mut input=data.into_bytes();
        match pick(17,16) {
            0=>input[(seed as usize>>8)%12]=i as u8,1=>input.truncate(pick(8,input.len() as u32)),
            2=>input=br#"{"runtimes":null}"#.to_vec(),3=>input=b"[]".to_vec(),
            4=>input=format!("{}0{}","[".repeat(i%131),"]".repeat(i%131)).into_bytes(),_=>()
        }
        if runtime(&input)==0 {success+=1}
        let text=format!("{seed}\n{}\r\n{}\0{}{}{}",
            if seed&1==0{"@main\n@main\n"}else{""},
            if seed&2==0{"      if active.remove(id) != nil {\n        Self.applyEffect(nil, to: scroll)\n      }"}else{""},
            if seed&4==0{"IOS_SCROLL_EDGE_PASSED ScrollEdgeHost"}else{""},
            if seed&8==0{"row-removal-reset UIScrollEdgeEffect"}else{""},char::from(i as u8));
        replace(&text,seed&16==0);
        let ok=seed&32==0;
        let bad=seed&64==0;
        let a=text.as_bytes();
        assert_eq!(k::at_windows_edge_verdict(ok,bad,a,a).unwrap(),ok&&!bad&&text.contains("IOS_SCROLL_EDGE_PASSED")&&text.contains("row-removal-reset"),"{text:?}");
        assert_eq!(k::at_windows_edge_symbols(ok,a,a).unwrap(),text.contains("ScrollEdgeHost")==ok&&(text.contains("UIScrollEdgeEffect")==ok),"{text:?}");
        count+=1
    }
    println!("{{\"generated\":{count},\"selected\":{success}}}");
}

