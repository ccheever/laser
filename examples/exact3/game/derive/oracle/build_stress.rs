// Compare the conversions used by look_bytes on generated Rust strings.
include!(concat!(env!("TMPDIR"),"/abi/derive.rs"));
#[allow(dead_code)]
mod pieces {
    use crate as gdr;
    include!("adapter/pieces.rs");
}
fn main(){
    let mut x=0x936b8a57c114329u64;
    let mut count=0;
    let limit=if cfg!(short){1000}else{1_000_000};
    let mut buf=[0u8;512];
    for i in 0..limit {
        x=x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let scalar=char::from_u32((x%0x110000) as u32).unwrap_or('Σ');
        let name=match i%7 {
            0=>String::new(),
            1=>format!("ß-{scalar}-π"),
            2=>format!("{scalar}\n\0a-Y"),
            3=>"a".repeat(i%127),
            _=>format!("slot-{x:x}-{scalar}")
        };
        let rust=name.replace('-',"_").to_uppercase();
        assert_eq!(pieces::package(&name),rust,"split {name:?}");
        let len=gdr_package(name.as_bytes(),&mut buf).unwrap();
        assert_eq!(len,rust.len() as i64,"name #{i} {name:?}");
        assert_eq!(&buf[..len as usize],rust.as_bytes(),"name #{i} {name:?}");
        let text=match i%10 {
            0=>String::new(),1=>format!("+{x}"),2=>format!("-{x}"),3=>format!("{x}0"),
            4=>format!("000{x}"),5=>format!("{scalar}{x}"),6=>format!("{x}\n"),
            7=>format!("{}{}",x,i),_=>x.to_string()
        };
        let stock=text.parse::<u64>().ok();
        assert_eq!(pieces::description(&text),stock,"split {text:?}");
        let k=gdr_description(text.as_bytes()).unwrap();
        assert_eq!((k.code,k.value),stock.map(|v|(0,v)).unwrap_or((3,0)),"digest #{i} {text:?}");
        let got=gdr_bake(true,true,name.as_bytes(),name.as_bytes(),text.as_bytes(),x).unwrap();
        assert_eq!(got,match stock {None=>3,Some(v) if v==x=>1,_=>5},"bake #{i} {text:?}");
        count+=1;
    }
    println!("{count}");
}
