// Seeded differential. These are the public Rust decoders, including their
// exact-consumption checks. The private path predicate is harvested verbatim.
#[allow(unused,non_snake_case)]
mod k { include!(env!("LANE_ABI")); }
include!(env!("LEAVES"));
use exact_game_core::{data, Data};
use exact_game_scene::*;
include!(env!("CEILING_FIXTURE"));

#[derive(Clone, Data)]
struct KeyTexts {
    digest: u64,
    #[data(owned)]
    texts: Vec<String>,
}
fn next(seed:&mut u32)->u32 {
    *seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}
fn change(bytes:&mut Vec<u8>, x:usize, tag:u8) {
    let at=(x>>5)%bytes.len();
    match x%10 {
        0=>bytes.truncate(at),
        1=>bytes.push(tag),
        2=>bytes[at]=tag,
        3=>bytes[at]^=1u8<<(x%8),
        4 if at+4<=bytes.len()=>bytes[at..at+4].copy_from_slice(&u32::MAX.to_le_bytes()),
        _=>{}
    }
}
fn bundle(x:u32, tag:u8)->Vec<u8> {
    let id=u64::from(x);
    let t=Table{row:id,keys:vec![0,id],at:vec![0,1],order:vec![1,0],rows:vec![tag;usize::from(tag%9)]};
    let p=Part{id,prefab:x&64!=0,params:id,
        nodes:vec![Node{key:(x&128!=0).then_some(id),parent:u32::MAX,first:x,count:u16::from(tag)}],
        paths:vec![KeyPath{node:x,path:vec![tag,0xff]}],
        rows:vec![Row{column:u16::from(tag),bytes:vec![tag;usize::from(tag%7)]}],
        holes:vec![Hole{row:x,path:vec![0,x],source:match x%3 {0=>Source::Node(x),1=>Source::Root,_=>Source::Param(x)}}]};
    let b=Bundle{format:FORMAT,hz:x,schemas:vec![Schema{id,shape:vec![tag;usize::from(tag%13)]};(x>>8&1) as usize],
        parts:vec![p;(x>>9&1) as usize],tables:vec![t;(x>>10) as usize%3]};
    let mut wire=data::encode(&b);
    // Vary every discriminant byte in the prefab and optional key slots.
    if b.schemas.is_empty() && !b.parts.is_empty() {
        if x%7==0 {wire[24]=tag;}
        if x%7==1 {wire[37]=tag;}
    }
    change(&mut wire,x as usize,tag);
    wire
}
fn limits(){
    {
        let (bytes,overhead)=largest();
        let original=data::decode::<Scenes>(&bytes).unwrap();
        let rows=original.bundle().tables[0].rows.len();
        assert_eq!(rows,HELD-overhead+4);
        assert_eq!(k::gs_table_bytes(&bytes,0).unwrap() as usize,rows);
        assert_eq!(k::gs_table_bytes(&bytes,1).unwrap(),u32::MAX);
        assert!(bytes[overhead..].iter().all(|&b| b==0));
        std::fs::write("table-prefix.bin",&bytes[..overhead]).unwrap();
    }
    for n in [HELD-1, HELD, HELD+1] {
        // A single schema with a large shape, then no parts or tables.
        let mut b=vec![0u8;n];
        b[..4].copy_from_slice(&FORMAT.to_le_bytes());
        b[4]=60;
        b[8]=1;
        b[20..24].copy_from_slice(&u32::try_from(n-32).unwrap().to_le_bytes());
        let ok=data::decode::<Scenes>(&b).is_ok();
        let a=k::gs_bundle(&b).unwrap();
        assert_eq!(ok,n<=HELD);
        assert_eq!(a.status==0,ok,"bundle length {n}");
        let observed=[a.format,a.hz,a.schemas,a.parts,a.tables,a.end];
        let end=u32::try_from(n).unwrap();
        assert_eq!(observed,if ok {[1,60,8,end-8,end-4,end]} else {[0;6]});
    }
}
mod layouts;
fn main(){
    let (layouts,valid)=layouts::compare();
    limits();
    let mut seed=0xa306bb21;
    let mut cells=vec![0;2048];
    let mut out=vec![0;1024];
    let mut accepted=[0usize;3];
    let mut count=0;
    for i in 0..1_000_000u32 {
        let x=next(&mut seed).rotate_left(13);
        let tag=i.to_le_bytes()[0];
        let bytes=bundle(x,tag);
        let parsed=data::decode::<Scenes>(&bytes);
        let header=k::gs_bundle(&bytes).unwrap();
        let n=k::gs_decode(&bytes,&mut cells).unwrap();
        assert_eq!(header.status==0,parsed.is_ok(),"gs_bundle {i} {bytes:02x?}");
        assert_eq!(n!=u32::MAX,parsed.is_ok(),"gs_decode {i} {bytes:02x?}");
        if let Ok(scene)=parsed {
            let b=scene.bundle();
            assert_eq!((header.format,header.hz),(b.format,b.hz),"header {i} {bytes:02x?}");
            let written=k::gs_encode(&cells[..n as usize],&mut out).unwrap();
            assert_eq!(&out[..written as usize],data::encode(b),"encode {i} {bytes:02x?}");
            for j in 0..=b.tables.len() {
                let size=b.tables.get(j).map_or(u32::MAX,|t|u32::try_from(t.rows.len()).unwrap());
                assert_eq!(k::gs_table_bytes(&bytes,u32::try_from(j).unwrap()).unwrap(),size,"rows {i} {bytes:02x?}");
            }
            accepted[0]+=1;
        } else {
            assert_eq!(k::gs_table_bytes(&bytes,0).unwrap(),u32::MAX,"invalid {i} {bytes:02x?}");
        }

        let y=next(&mut seed).rotate_left(11);
        let digest=u64::from(y);
        let mut labels=key_texts(digest,["","雪","a\n","a\0b","lamp"]);
        if y%4==0 {labels[20]=tag;}
        change(&mut labels,(y>>3) as usize,tag);
        let checked=x&0x40!=0;
        let installed=x&0x80!=0;
        let wanted=digest^u64::from(x>>10&1);
        let decoded=data::decode::<KeyTexts>(&labels);
        if let Ok(v)=&decoded {
            let mut cursor=0;
            for text in &v.texts {
                let span=k::gs_label(&labels,cursor).unwrap();
                assert_eq!(&labels[span.begin as usize..span.end as usize],text.as_bytes(),"span {i} {labels:02x?}");
                cursor=span.end;
            }
            assert_eq!(k::gs_label(&labels,cursor).unwrap().end,u32::MAX,"extra {i} {labels:02x?}");
        }
        let code=match decoded {
            Err(_)=>1, Ok(v) if checked && v.digest!=wanted=>2,
            Ok(_) if installed=>3, Ok(_)=>0
        };
        assert_eq!(k::gs_names(&labels,wanted,checked,installed).unwrap(),code,"names {i} {labels:02x?}");
        accepted[1]+=usize::from(code==0);

        let mut path=match y%19 {
            0|1=>vec![b'a';256+(y%19) as usize],
            2|3=>format!("{}x","a/".repeat(32+(y%19-2) as usize)).into_bytes(),
            4|5=>format!("{}0","a.".repeat(15+(y%19-4) as usize)).into_bytes(),
            _=>format!("a_{x}/{}.{}",x%100,y%10).into_bytes()
        };
        if x&8!=0 {let j=y as usize%path.len(); path[j]=tag;}
        let expected=std::str::from_utf8(&path).is_ok_and(is_path);
        assert_eq!(k::gs_is_path(&path).unwrap(),expected,"path {i} {path:02x?}");
        accepted[2]+=usize::from(expected);
        count+=1;
    }
    assert!(accepted.iter().all(|&a|a!=0 && a<count));
    println!("{count} {} {} {} {layouts} {valid}",accepted[0],accepted[1],accepted[2]);
}
