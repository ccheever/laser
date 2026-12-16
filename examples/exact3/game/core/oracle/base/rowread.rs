#![allow(dead_code, unused_imports)]
include!("rowread_game.rs");
use exact_game_core::data::Writer;

struct Sample;
impl Game for Sample {
    type Args = ();
    fn registration() -> Registration { Registration::new().list(list()) }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn send(bytes:&[u8]) {
    eprintln!("{}",bytes.len());
    for block in bytes.chunks(8) {
        let mut word=[0u8;8];
        word[..block.len()].copy_from_slice(block);
        eprintln!("{}",u64::from_le_bytes(word));
    }
}

fn failure(e:DecodeError) -> [u64;5] {
    match e {
        DecodeError::End{at}=>[1,at as u64,0,0,0],
        DecodeError::Invalid{at,what}=>{
            let why=match what {
                "a bool"=>1, "a length within the bytes"=>2, "a count within the bytes"=>3,
                "UTF-8"=>4, "the end of the value"=>5, "a row staged once"=>100,
                _=>panic!("{what}"),
            };
            [2,at as u64,why,0,0]
        }
        DecodeError::UnknownVariant{ty,tag}=>[5,0,0,ty,tag as u64],
        DecodeError::TooLong{capacity,len}=>[6,capacity as u64,len as u64,0,0],
        other=>panic!("{other:?}"),
    }
}

fn exercise(slot:usize, base:Vec<u8>) {
    let c=&list().columns[slot];
    let mut w=Writer::new();
    (c.kind)(64).shape().unwrap().encode(&mut w);
    let (size,align) = if slot==0 {
        (std::mem::size_of::<Fighter>(),std::mem::align_of::<Fighter>())
    } else {
        (std::mem::size_of::<Pack>(),std::mem::align_of::<Pack>())
    };
    eprintln!("{}\n{size}\n{align}",c.id);
    send(w.as_bytes());
    let mut cases:Vec<_>=(0..=base.len()).map(|i|base[..i].to_vec()).collect();
    for i in 0..base.len() {
        let mut changed=base.clone();
        changed[i]^=255;
        cases.push(changed);
    }
    let mut extra=base.clone();
    extra.push(0);
    cases.push(extra);
    if slot==0 {
        let mut many=base[..28].to_vec();
        many.extend(5u32.to_le_bytes());
        many.extend([1,2,3,4,5]);
        many.extend(&base[34..]);
        cases.push(many);
        let mut long=base[..21].to_vec();
        long.extend(13u32.to_le_bytes());
        long.extend([b'X';13]);
        long.extend(&base[28..]);
        cases.push(long);
    }
    eprintln!("{}",cases.len());
    let mut sim=Sim::new::<Sample>((),23,Identity::default()).unwrap();
    sim.edit(|world| {
        let mut batch=world.staging(cases.len() as u32).unwrap();
        let results:Vec<_>=cases.iter().enumerate().map(|(i,bytes)| {
            send(bytes);
            match batch.stage(c.id,i as u32,bytes) {
                Ok(())=>[0;5],
                Err(Unstaged::Row(e))=>failure(e),
                Err(other)=>panic!("{other:?}"),
            }
        }).collect();
        let entities=batch.commit();
        for (r,entity) in results.into_iter().zip(entities) {
            for word in r {println!("{word}");}
            let saved=if slot==0 { world.get::<Fighter>(entity).as_deref().map(encode) }
                      else { world.get::<Pack>(entity).as_deref().map(encode) };
            assert_eq!(saved.is_some(),r[0]==0);
            let bytes=saved.unwrap_or_default();
            let hash=bytes.iter().fold(0u64,|h,b|h.wrapping_mul(257).wrapping_add(*b as u64));
            println!("{}\n{hash}",bytes.len());
        }
    });
}
fn main() {
    exercise(0,encode(&fighter()));
    exercise(1,encode(&Pack {
        table:Shared::new(Table{rows:vec![0.5,-0.0,1.5]}),
        items:vec![1,255,12345],
        label:"pack \u{20ac}".to_owned(),
    }));
}
