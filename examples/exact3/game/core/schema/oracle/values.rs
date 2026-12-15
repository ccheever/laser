use exact_game_core::{data::{self, Data, DecodeError, Shape}, Registration};
use std::io::Write;
include!(concat!(env!("SCHEMA_DIR"), "/oracle/adapter/shapes.rs"));

fn record(line: String) {
    let mut f=std::fs::OpenOptions::new().append(true).create(true).open("values.txt").unwrap();
    writeln!(f,"{line}").unwrap();
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() { return "-".into() }
    bytes.iter().map(|b|format!("{b:02x}")).collect()
}

fn error(e:&DecodeError)->String {
    use DecodeError::*;
    match e {
        End{at}=>format!("1 {at} 0 0 0"),
        Invalid{at,what}=>format!("2 {at} {} 0 0",match *what {
            "a bool"=>1, "a length within the bytes"=>2,"a count within the bytes"=>3,
            "table row count exceeds remaining input bytes"=>9,
            "UTF-8"=>4, "the end of the value"=>5,
            "a growing list whose items encode to at least one byte"=>6, "no row"=>7,
            _=>panic!("{what}")
        }),
        UnknownVariant{ty,tag}=>format!("5 0 0 {ty} {tag}"),
        TooLong{capacity,len}=>format!("6 0 0 {capacity} {len}"),
        _=>panic!("{e}"),
    }
}

fn emit(shape:Shape, src:&[u8], count:u32, store:bool, result:Result<Vec<u8>,&DecodeError>) {
    let mut w=data::Writer::new();
    shape.encode(&mut w);
    let mut caps=vec![];
    capacities(&shape,&mut caps);
    let caps=caps.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    let answer=match result {
        Ok(v)=>format!("0 0 0 0 0 {}",hex(&v)),
        Err(e)=>format!("{} -",error(e)),
    };
    record(format!("rows {} {caps} {count} {} {store} {answer}",hex(w.as_bytes()),hex(src)));
}

fn observe<T:Data>(src:&[u8])->Result<T,DecodeError> {
    let value=data::decode::<T>(src);
    let shape=if std::any::type_name::<T>()==std::any::type_name::<Vec<()>>() {
        // Vec::shape asserts at declaration time for zero-width items.
        Shape::Seq(Box::new(<()>::shape()),data::Cap::NONE)
    } else { T::shape() };
    emit(shape,src,1,false,value.as_ref().map(data::encode));
    value
}

fn rows(reg: &Registration,id:u64,n:u32,bytes:&[u8]) {
    let mut w=data::Writer::new();
    let result=reg.read_rows(id,n,bytes,&mut w).unwrap();
    if let Ok(read)=result { assert_eq!(read,bytes.len()); }
    else { assert!(w.as_bytes().is_empty()); }
    emit(reg.saved_column(id).unwrap().1,bytes,n,true,result.as_ref().map(|_|w.as_bytes().to_vec()));
}

#[test]
fn more_values() {
    for bits in [0x80000000u32,0,0x7fc00001,0xffa00000,0x7f800000] {
        let _=observe::<f32>(&bits.to_le_bytes());
    }
    for bits in [0x7ff0000000000001u64,0xfff0000000000000,0x8000000000000000] {
        let _=observe::<f64>(&bits.to_le_bytes());
    }
    let _=observe::<String>(&[1,0,0,0,0xff]);
    let _=observe::<String>(&[2,0,0,0,1]);
    let _=observe::<data::Seq<(),4>>(&u32::MAX.to_le_bytes());
    let _=observe::<Vec<()>>(&[1,0,0,0,0]);
    let _=observe::<derive_names::Gesture>(&data::encode(&derive_names::Gesture::Still)).unwrap();
}

mod values;
mod derive_names;
mod declarations;

include!(concat!(env!("SCHEMA_DIR"), "/oracle/paths.rs"));
