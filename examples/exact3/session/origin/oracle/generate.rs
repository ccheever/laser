use std::hint::black_box;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
mod k {include!("origin.rs");}

use k::{ses_origin_field,ses_origin_record,ses_origin_range,ses_origin_host};
include!("host.rs");

fn check_host(value: Value) -> bool {
    use exact_session_host::Record;
    let expected=match serde_json::from_value::<Record>(value.clone()) {
        Ok(Record::SetToken{..})=>20,
        Ok(Record::SetStyle{..})=>21,
        _=>u32::MAX,
    };
    assert_eq!(host_tag(&value),expected,"host {value}");
    expected!=u32::MAX
}

fn hosts(i: u32, seed: u64) -> usize {
    use serde_json::json;
    let text=match i%4 {
        0=>String::new(),
        1=>format!("{seed}\0π\n"),
        2=>format!("{}",(seed>>13) as i32),
        _=>"🦀".repeat((seed%7) as usize),
    };
    let atom=match (seed>>12)%6 {
        0=>json!(null),1=>json!(i),2=>json!([]),3=>json!({}),_=>json!(text),
    };
    let range=match (seed>>24)%9 {
        0=>json!([]),1=>json!([text]),2=>json!([text,atom,0]),
        3=>json!([text,atom]),4=>json!({"bounds":atom,"step":text}),
        5=>json!({"bounds":text,"step":atom}),6=>json!({"bounds":text,"extra":1}),
        7=>json!(null),_=>atom.clone(),
    };
    let mut yes=check_host(json!({"set_token":{"name":text,"value":text,"range":range}})) as usize;
    let key=match (seed>>32)%6 {0=>"get_token",1=>"set_style!",2=>"set_token",_=>"set_style"};
    let mut entry=json!({"test_id":text,"property":text,"value":text,"name":text});
    match (seed>>7)%12 {
        0=>{entry.as_object_mut().unwrap().remove("value");},
        1=>{entry.as_object_mut().unwrap().remove("test_id");},
        2=>entry["property"]=atom,
        3=>entry["test_id"]=atom,
        4=>entry=json!([text,text,atom]),
        5=>entry=json!(null),
        6=>entry["bounds"]=atom,
        7=>entry["name"]=atom,
        _=>entry["value"]=atom,
    }
    let mut value=json!({(key):entry});
    if i%17==0 {value["other"]=json!(false);}
    yes+=check_host(value) as usize;
    yes
}

fn check_root(root:&[u8], path:&[u8], width:usize) {
    fn page(bytes:&[u8], at:u64, width:usize)->(&[u8],bool) {
        let bytes=&bytes[at as usize..];
        let n=bytes.len().min(width);
        (&bytes[..n],n==bytes.len())
    }
    let expected=Path::new(std::ffi::OsStr::from_bytes(path))
        .starts_with(Path::new(std::ffi::OsStr::from_bytes(root)));
    let mut scan=k::SesTransportRoot::default();
    for _ in 0..2*(root.len()+path.len()+1) {
        let (a,last_a)=page(root,scan.left.at,width);
        let (b,last_b)=page(path,scan.right.at,width);
        match k::ses_origin_root(&mut scan,false,1,a,b,last_a,last_b).unwrap() {
            2|3=>continue, // Supply the same root again on a canonicalization request.
            result=>{assert_eq!(result,expected as u32,"{root:?} {path:?} {width}"); return}
        }
    }
    panic!("root walk did not progress")
}

fn main(){
    let mut seed=37u64;
    let mut buf=[0u8;1024];
    let mut cursor=[0];
    let mut paths=0;
    let mut errors=0;
    let mut ids=0;
    let mut writers=0usize;
    let mut seen=0usize;
    let n=std::env::args().nth(1).unwrap().parse::<u32>().unwrap();
    for i in 0..n {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let path=format!("/{}{}/./..//{}/.{}",[".","..","π","/","a","//"][i as usize%6],seed%7,seed,if i%2==0{"/"}else{"."});
        let expected=Path::new(&path).components().collect::<std::path::PathBuf>();
        let n=k::ses_origin_path(path.as_bytes(),&mut buf).unwrap();
        assert_eq!(&buf[..n as usize],expected.as_os_str().as_bytes(),"{path}");
        assert_eq!(k::ses_origin_parent(&buf[..n as usize]).unwrap() as usize,expected.parent().unwrap().as_os_str().as_bytes().len());
        let root=match i%5 {0=>"/",1=>"/a",2=>"/..",3=>"/π",_=>path.as_str()};
        check_root(root.as_bytes(),path.as_bytes(),1+(seed%32) as usize);
        paths+=1;
        let key=if seed&1!=0{"app"}else{"a\\u0070p"};
        let value=match (seed>>9)%9{
            0=>String::from("null"),1=>"true".into(),2=>"[]".into(),3=>"{} ".into(),
            4=>"1e999".into(),5=>"\"\"".into(),6=>"\":\\u0000\"".into(),
            7=>"\":\\uD83D\\uDE3A\"".into(),_=>format!("\"{seed}\"")
        };
        let mut text=format!("{{\"app\":{{\"id\":\"first\"}},\"{key}\":{{\"id\":{value},\"x\":[1,2,{{\"id\":1}}]}}}}").into_bytes();
        match seed%11 {
            0=>{text.truncate(i as usize%text.len());},
            1=>{let pos=i as usize%text.len();text[pos]=(i>>3) as u8;},
            2=>text.extend_from_slice(b"\n garbage"),
            3=>text.extend_from_slice(b"\r\n "),
            4=>{let depth=(seed%131) as usize;text=[vec![91;depth],text,vec![93;depth]].concat();},
            _=>{}
        }
        let actual=k::ses_origin_manifest(black_box(&text),&mut cursor,&mut buf).unwrap();
        let expected=std::str::from_utf8(&text).ok().and_then(|s|serde_json::from_str::<serde_json::Value>(s).ok());
        if let Some(doc)=expected{
            let id=doc.pointer("/app/id").and_then(|v|v.as_str()).unwrap_or("");
            assert_eq!(actual,id.len() as i64,"{text:?}");
            assert_eq!(&buf[..id.len()],id.as_bytes(),"{text:?}");
            if !id.is_empty(){ids+=1;}
        }else{
            assert!(actual< -1,"{text:?} {actual}");
            if let Ok(s)=std::str::from_utf8(&text) {
                let why=serde_json::from_str::<serde_json::Value>(s).unwrap_err().to_string();
                let n=k::ses_origin_error(&text,(-actual) as u32,cursor[0],&mut buf).unwrap();
                assert_eq!(std::str::from_utf8(&buf[..n as usize]).unwrap(),why,"{s:?}");
            }
            errors+=1;
        }
        let checked=k::ses_origin_read(0,&text,b"first",&mut buf).unwrap();
        if let Ok(s)=std::str::from_utf8(&text) {
            match serde_json::from_str::<serde_json::Value>(s) {
                Ok(doc)=>{
                    let id=doc.pointer("/app/id").and_then(|v|v.as_str()).unwrap_or("");
                    let tag=match id {""=>1,"first"=>0,_=>16};
                    assert_eq!(checked.tag,tag,"{text:?}");
                    if tag==16 {
                        assert_eq!(&buf[..checked.count as usize],id.as_bytes(),"{text:?}");
                    }
                },
                Err(e)=>{
                    assert_eq!(checked.tag,26,"{text:?}");
                    assert_eq!(&buf[..checked.count as usize],e.to_string().as_bytes(),"{text:?}");
                }
            }
        } else {
            assert_eq!(checked.tag,29,"{text:?}");
        }
        writers+=hosts(i,seed);
        seen+=2;
    }
    println!("{paths} {errors} {ids} {seen} {writers}");
}
