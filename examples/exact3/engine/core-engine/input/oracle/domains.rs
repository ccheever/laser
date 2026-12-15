use crate::k;
use exact_engine_api::{MAX_NATIVE_KEY_BYTES,Verdict};
use exact_scene::NativeEvent;
include!("bodies.rs");

fn compare(raw: &[u8], request:u64, index:usize) -> [u64;10] {
    let utf8=std::str::from_utf8(raw).ok();
    let mut position=[91;2];
    let mut size=[92;2];
    let mut text=[0;1024];
    let mut ends=[0;5];
    let mut wire=[0u64;10];
    wire[1]=91;
    wire[2]=91;
    wire[3]=16;
    wire[4]=92;
    wire[5]=92;
    wire[6]=255;
    if let Some(s)=utf8 {
        if let Ok((offset,maximum))=scroll(s) {
            wire[0]=1+u64::from(maximum.is_some());
            wire[1]=offset.to_bits();
            if let Some(x)=maximum {wire[2]=x.to_bits()}
        }
        if let Ok(result)=native_size(request,s){
            wire[3]=u64::from(result.is_some());
            if let Some((w,h))=result{
                wire[4]=w.to_bits() as u64;
                wire[5]=h.to_bits() as u64;
            }
        }
        wire[6]=scheme(s) as u64;
        wire[7]=u64::from(secure(Some(s)));
        if let Some(p)=exact_scene::parse_reorder_drop_payload(s) {
            wire[8]=1;
            wire[9]=u64::from(p.before_key.is_some());
            let mut start=0;
            let mut want=[0;5];
            let mut bytes=Vec::new();
            for (i,word) in [p.item_key,p.before_key.unwrap_or_default(),p.from_list_id,p.to_list_id].iter().enumerate(){
                bytes.extend_from_slice(word.as_bytes());
                start+=word.len() as u32;
                want[i]=start;
            }
            want[4]=wire[9] as u32;
            assert_eq!(k::scene_parse_reorder_drop_payload(raw,&mut text,&mut ends),Ok(1),"{index} {s}");
            assert_eq!(ends,want,"{index} {s}");
            assert_eq!(text[..bytes.len()],bytes,"{index} {s}");
        }
    }
    let scroll=k::ce_report_scroll(raw,&mut position).unwrap();
    let status=k::ce_input_size(request,raw,&mut size).unwrap();
    let reorder=k::scene_parse_reorder_drop_payload(raw,&mut text,&mut ends).unwrap();
    let got=[scroll as u64,position[0],position[1],status as u64,size[0] as u64,size[1] as u64,
        k::ce_input_scheme(raw).unwrap() as u64,k::ce_input_password(raw).unwrap() as u64,
        reorder as u64,ends[4] as u64];
    assert_eq!(wire,got,"case {index} {raw:?}");
    wire
}

pub fn vectors(){
    for tag in [0,6,7,39] {
        let kind=NativeEvent::of(tag).unwrap();
        for n in [0,1,255,256,257,usize::MAX] {
            let yes=check_key_bytes(kind,n).is_ok();
            assert_eq!(k::ce_key_payload_bound(tag,n as u64),Ok(yes));
            println!("key\t{tag}\t{n}\t{yes}");
        }
    }
    for (i,s) in include_str!("domains.txt").lines().enumerate() {
        for request in 0..=1 {
            let wire=compare(s.as_bytes(),request,i);
            let hex=s.bytes().map(|b|format!("{b:02x}")).collect::<String>();
            println!("text\t{request}\t{hex}\t{wire:?}");
        }
    }
}

pub fn campaign(){
    let mut seed=0x5ca11ab1eu64;
    let mut draw=|n:usize|{
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed>>32) as usize % n
    };
    let atoms=["0","-0","1","1.5","-1","1e-46","1e39","1e300","1e309","nan","Infinity","4.","+8","1e-9","","\n","01","é","\\u0000","\\ud801\\udc10","\\ud800"];
    let mut count=0;
    let mut invalid=0;
    let mut hits=[0;5];
    for i in 0..1_000_000 {
        let a=atoms[draw(atoms.len())];
        let b=atoms[draw(atoms.len())];
        let mut bytes=match i%10 {
            0|1=>format!("{a}/{b}"),
            2|3=>format!("{a},{b}"),
            4=>format!("[\"{a}\",null,\"{b}\",\"a\"]"),
            5=>format!(" [\"{a}\",\"{b}\",\"b\",\"z\"] "),
            6=>["SYSTEM","auto","Dark","LIGHT"," PaSsWoRd","\u{2002}dark\t","password","PassWord"][draw(8)].into(),
            7=>format!("{}e{}",draw(999999),draw(500)),
            8=>a.repeat(draw(66)),
            _=>format!("[\"{}\",null,\"a\",\"b\"]",a.repeat(draw(1050))),
        }.into_bytes();
        if draw(4)==0 { bytes.insert(draw(bytes.len()+1),draw(256) as u8); }
        if std::str::from_utf8(&bytes).is_err(){invalid+=1;}
        let result=compare(&bytes,u64::from(draw(12)==0),i);
        for (i,b) in [result[0]!=0,result[3]!=16,result[6]!=255,result[7]!=0,result[8]!=0].iter().enumerate() {
            if *b {hits[i]+=1}
        }
        count+=1;
    }
    println!("{count} {invalid} {} {} {} {} {}",hits[0],hits[1],hits[2],hits[3],hits[4]);
}
