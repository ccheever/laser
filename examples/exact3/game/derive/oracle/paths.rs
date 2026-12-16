// Pass the same spelling to K and the real const constructors from the
// unmodified asset dependency. A missing separator panics in Rectangle.
include!(concat!(env!("TMPDIR"),"/abi/derive.rs"));
use exact_game_asset::{Asset,Picture,Sound,Texture,Model,Rectangle};

#[allow(dead_code)]
mod pieces {
    use crate as gdr;
    include!("adapter/pieces.rs");
}
fn main(){
    let old=std::panic::take_hook();
    let hook=std::sync::Arc::new(old);
    let forward=hook.clone();
    std::panic::set_hook(Box::new(move |p|{
        if !p.to_string().contains("a rectangle is written") { forward(p); }
    }));
    let mut x=0x17761b2debb022efu64;
    let mut count=0u64;
    let mut refused=0u64;
    for i in 0..if cfg!(short){1024}else{1_000_000} {
        x=x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let c=char::from_u32((x%0x110000) as u32).unwrap_or('π');
        let path=match i%256 {
            0=>String::new(),1=>format!("missing-{x}"),2=>"#".into(),
            3=>format!("{c}#"),4=>format!("#{c}"),5=>format!("a\0{c}\n#b\r{x}"),
            6=>format!("{}#{}","a".repeat(i%1024),"π".repeat(i%31)),
            _=>format!("名/{c}#{x:x}#frame-{}",x>>12),
        };
        macro_rules! check {
            ($ty:ident) => {{
                let kind=$ty::KIND as u32;
                assert_eq!(gdr_asset_kind(stringify!($ty).as_bytes()).unwrap(),kind,"{path:?}");
                let row=gdr_asset(path.as_bytes(),kind,0,0,0,0,0).unwrap();
                assert_eq!((row.code,row.handle,row.key),(0,$ty::named(&path).0,0),"{path:?}");
            }}
        }
        check!(Picture); check!(Sound); check!(Texture); check!(Model);
        let kind=Rectangle::KIND as u32;
        assert_eq!(gdr_asset_kind(b"Rectangle").unwrap(),kind,"{path:?}");
        let row=gdr_asset(path.as_bytes(),kind,0,0,0,0,0).unwrap();
        let split=pieces::asset(&path,kind,0,0,0);
        assert_eq!((split.code,split.handle,split.key),(row.code,row.handle,row.key),"split {path:?}");
        assert_eq!(pieces::asset(&path,1,0,0,0).handle,Picture::named(&path).0,"split {path:?}");
        match std::panic::catch_unwind(|| Rectangle::named(&path)) {
            Ok(r)=>assert_eq!((row.code,row.handle,row.key),(0,r.picture.0,r.key),"{path:?}"),
            Err(e)=>{
                let msg=e.downcast_ref::<&str>().copied().or_else(||e.downcast_ref::<String>().map(String::as_str));
                assert_eq!(msg,Some("a rectangle is written `<picture path>#<name>`"),"{path:?}");
                assert_eq!(row.code,2,"{path:?}");
                refused+=1;
            }
        }
        count+=1;
    }
    std::panic::set_hook(Box::new(move |p|hook(p)));
    println!("{count} {refused}");
}
