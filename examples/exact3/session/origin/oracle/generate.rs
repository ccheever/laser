use std::hint::black_box;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
mod k {include!("origin.rs");}

fn main(){
    let mut seed=37u64;
    let mut buf=[0u8;1024];
    let mut cursor=[0];
    let mut paths=0;
    let mut errors=0;
    let mut ids=0;
    for i in 0..1_000_000u32 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let path=format!("/{}{}/./..//{}/.{}",[".","..","π","/","a","//"][i as usize%6],seed%7,seed,if i%2==0{"/"}else{"."});
        let expected=Path::new(&path).components().collect::<std::path::PathBuf>();
        let n=k::ses_origin_path(path.as_bytes(),&mut buf).unwrap();
        assert_eq!(&buf[..n as usize],expected.as_os_str().as_bytes(),"{path}");
        assert_eq!(k::ses_origin_parent(&buf[..n as usize]).unwrap() as usize,expected.parent().unwrap().as_os_str().as_bytes().len());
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
    }
    println!("{paths} {errors} {ids}");
}
