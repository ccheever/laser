#![allow(dead_code, unused_imports)]
use exact_game_core::{ResourceEntry, data::{About, DecodeError, Form, Reader, Shape, Writer}};
mod k { include!(env!("SCHEMA_ABI")); }
mod camp {
    include!("table.rs");
    pub fn exercise() {
        let mut bytes=vec![3,0,0,0];
        for bits in [0x80000000u32,0xffa00001,0x3f800000] {
            bytes.extend(bits.to_le_bytes());
        }
        super::compare(&list().resources[0],1,bytes);
    }
}
mod initial {
    include!("resource_blob.rs");
    pub fn exercise() {
        super::compare(&list().resources[0],2,encode(&Blob(vec![255,0,5,64])));
        super::compare(&list().resources[1],3,encode(&Seen(232)));
    }
}

fn compare(entry: &ResourceEntry, body: u32, bytes: Vec<u8>) {
    let shape=(entry.shape)();
    let mut encoded=Writer::new();
    shape.encode(&mut encoded);
    let Shape::Record(root)=shape else { panic!() };
    let About::Record(short,fields)=(entry.about)() else { panic!() };
    let form=match fields.form {Form::Named=>0,Form::Positional=>1,Form::Unit=>2};
    let child=match (fields.fields[0].about)() {
        About::Plain=>0,
        About::Items(item)=>{assert!(matches!(item(),About::Plain));3}
        _=>panic!(),
    };
    let mut wire=[0;19];
    let mut names=[0;32];
    let mut info=k::gc_schema_info(body,entry.id,&mut wire,&mut names).unwrap();
    let control=std::env::var("CATALOG_CONTROL").unwrap_or_default();
    if control=="info" {info.form^=1;}
    let wire=&wire[..info.width as usize];
    assert_eq!(encoded.as_bytes(),wire);
    assert_eq!((info.form,info.child),(form,child));
    let mut start=0;
    for (name,len) in [(root.name,info.declared),(short,info.short),(root.fields[0].name,info.field)] {
        let end=start+len as usize;
        assert_eq!(&names[start..end],name.as_bytes());
        start=end;
    }
    let mut cases:Vec<_>=(0..=bytes.len()).map(|n|bytes[..n].to_vec()).collect();
    cases.push([bytes.as_slice(),&[5,0,0]].concat());
    cases.push(vec![255,255,255,255,0]);
    for data in cases {
        let src=[&[9,17][..],&data].concat();
        let mut r=Reader::new(&src);
        r.take(2).unwrap();
        let result=(entry.decode)(&mut r);
        for canonical in [false,true] {
            let mut dst=vec![0;src.len()];
            let mut got=k::gc_schema_open_resource(body,entry.id,wire,&src,2,canonical,&mut dst).unwrap();
            if control=="decode" {got.pos^=1;}
            assert_eq!(got.pos as usize,r.position());
            match &result {
                Ok(value)=>{
                    let mut w=Writer::new();
                    value.encode(&mut w);
                    assert_eq!(got.code,0);
                    assert_eq!(&dst[..r.position()-2],if canonical {w.as_bytes()} else {&src[2..r.position()]});
                }
                Err(DecodeError::Invalid{at,what})=>{
                    assert_eq!(*what,"a count within the bytes");
                    assert_eq!((got.code,got.at),(2,*at as u32));
                }
                Err(DecodeError::End{at})=>assert_eq!((got.code,got.at),(1,*at as u32)),
                Err(e)=>panic!("{e:?}"),
            }
            println!("checked {body} {canonical}");
        }
    }
}
fn main() {
    camp::exercise();
    initial::exercise();
}
