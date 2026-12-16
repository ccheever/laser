#![allow(dead_code, unused_imports)]
include!("worldbatch_game.rs");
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

fn submit(batch: &mut Staging<'_>, id: u64, k: u32, bytes: &[u8]) {
    eprintln!("{id}\n{k}");
    send(bytes);
    let status=match batch.stage(id,k,bytes) {
        Ok(())=>[0;5],
        Err(Unstaged::Row(e))=>failure(e),
        Err(Unstaged::Column(id))=>[10,0,0,id,0],
    };
    for word in status {println!("{word}");}
}

fn main() {
    let list=list();
    let ids=[list.columns[0].id,list.columns[1].id];
    for slot in 0..2 {
        let c=&list.columns[slot];
        let mut w=Writer::new();
        (c.kind)(64).shape().unwrap().encode(&mut w);
        let (size,align) = if slot==0 {
            (std::mem::size_of::<Fighter>(),std::mem::align_of::<Fighter>())
        } else {
            (std::mem::size_of::<Pack>(),std::mem::align_of::<Pack>())
        };
        eprintln!("{}\n{size}\n{align}",c.id);
        send(w.as_bytes());
    }
    let mut sim=Sim::new::<Sample>((),23,Identity::default()).unwrap();
    sim.edit(|world| {
        let initial: Vec<_>=(0..63).map(|_|world.spawn(())).collect();
        world.despawn(initial[45]);
        world.despawn(initial[2]);
        for pass in 0..3 {
            let count=if pass==1 {3} else {7};
            let mut batch=world.staging(count).unwrap();
            println!("{}",batch.world().len());
            for k in 0..count {
                let entity=batch.entity(k);
                println!("{}\n{}",entity.index,entity.generation);
            }
            eprintln!("{count}\n{}\n{}",u8::from(pass!=1),count*4+1);
            submit(&mut batch,u64::MAX,u32::MAX,&[]);
            for k in (0..count).rev() {
                let serial=(pass*10+k) as u8;
                let pack=Pack {
                    table:Shared::new(Table{rows:vec![0.5,-0.0,1.5]}),
                    items:vec![serial as u32,255,12345],
                    label:format!("batch {serial} €"),
                };
                let mut value=fighter();
                value.grid[1]=i16::from(serial);
                let a=encode(&value);
                let b=encode(&pack);
                submit(&mut batch,ids[1],k,&b[..b.len()-1]);
                submit(&mut batch,ids[1],k,&b);
                submit(&mut batch,ids[1],k,&[]);
                if k%3==0 {submit(&mut batch,ids[0],k,&a[..1]);}
                else {submit(&mut batch,ids[0],k,&a);}
            }
            if pass==1 {drop(batch);println!("{}",world.len());continue;}
            let made=batch.commit();
            println!("{}",world.len());
            for entity in made {
                assert!(world.alive(entity));
                println!("{}\n{}",entity.index,entity.generation);
                for bytes in [
                    world.get::<Fighter>(entity).as_deref().map(encode),
                    world.get::<Pack>(entity).as_deref().map(encode),
                ] {
                    let bytes=bytes.unwrap_or_default();
                    let hash=bytes.iter().fold(0u64,|h,b|h.wrapping_mul(257).wrapping_add(*b as u64));
                    println!("{}\n{hash}",bytes.len());
                }
            }
        }
    });
}
