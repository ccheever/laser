include!("abi/capture.rs");
use std::path::PathBuf;
use std::os::unix::ffi::{OsStringExt,OsStrExt};
#[derive(Default)]
struct LowerCx {
    icon_paths:Option<Vec<PathBuf>>,candidates:Vec<(String,bool)>,
    retention:Option<()>,rows:(),left:(),design_scan:Option<()>,
}
#[allow(dead_code)]
struct LowerCapture {
    icon_paths:Vec<PathBuf>,synthetic_candidates:Vec<(String,bool)>,
    retention:Option<()>,rows:(),left:(),design_scan:Option<()>,
}
include!("stock.rs");
fn next(s:&mut host::Session,index:u32)->Option<(Vec<u8>,bool)> {
    let mut info=[0;2];
    let mut dst=[0;3];
    let bytes=match s.transfer(index,2,&[],false,&mut dst,&mut info).unwrap() {
        3=>return None,
        2=>{
            let mut buf=vec![0;info[0] as usize];
            assert_eq!(s.transfer(index,2,&[],false,&mut buf,&mut info),Ok(1));
            buf
        }
        1=>dst[..info[0] as usize].to_vec(),
        _=>panic!(),
    };
    Some((bytes,info[1]!=0))
}
fn main(){
    let count:usize=std::env::args().nth(1).unwrap().parse().unwrap();
    let mut x=0x5c1fcb9a148aea53_u64;
    let mut s=host::Session::new(2).unwrap();
    for i in 0..2 {s.create(i).unwrap();}
    let mut cx=LowerCx::default();
    let mut refused=0;
    for i in 0..count {
        x=x.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut bytes=match i {
            0..=255=>vec![i as u8],
            256=>vec![b'a';65537],
            _ if x%4==0=>format!("val([{{\n{x}}}])☃\0").into_bytes(),
            _ if x%4==1=>vec![],
            _ if x%4==2=>format!("dir/{x}.svg").into_bytes(),
            _=>x.to_be_bytes().to_vec(),
        };
        let strict=x>>63==0;
        assert_eq!(s.transfer(0,0,&bytes,false,&mut [],&mut []),Ok(0));
        cx.icon_paths.get_or_insert_default().push(std::ffi::OsString::from_vec(bytes.clone()).into());
        let reply=s.transfer(1,1,&bytes,strict,&mut [],&mut []);
        match String::from_utf8(bytes.clone()){
            Ok(text)=>{assert_eq!(reply,Ok(0),"case {i} {bytes:?}");cx.candidates.push((text,strict));}
            Err(_)=>{assert_eq!(reply,Ok(5),"case {i} {bytes:?}");refused+=1;}
        }
        bytes.fill(0);
        if i%31==30 || i+1==count {
            let capture=cx.take_capture();
            for path in capture.icon_paths {
                assert_eq!(next(&mut s,0),Some((path.as_os_str().as_bytes().to_vec(),false)),"case {i}");
            }
            for (text,strict) in capture.synthetic_candidates {
                assert_eq!(next(&mut s,1),Some((text.into_bytes(),strict)),"case {i}");
            }
            assert!(cx.take_capture().icon_paths.is_empty());
            for k in 0..2 {
                assert_eq!(next(&mut s,k),None);
                assert_eq!(s.transfer(k,3,&[],false,&mut [],&mut []),Ok(6));
                assert_eq!(next(&mut s,k),None);
            }
        }
    }
    println!("paths {count}, candidates {count}, invalid UTF-8 {refused}");
}
