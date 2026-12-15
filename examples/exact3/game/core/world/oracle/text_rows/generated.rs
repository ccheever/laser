#[allow(dead_code, unused_imports)]
mod gc { include!(env!("GC_ABI")); }

fn next(r:&mut u64) -> u64 {
    *r ^= *r << 13;
    *r ^= *r >> 7;
    *r ^= *r << 17;
    *r
}

fn main() {
    let (saved,widths)=schema();
    let slot=widths.iter().position(|w|*w==9).unwrap() as u32;
    let slots=widths.len() as u32;
    let mut store=[0u32;6+34*32];
    let mut cells=vec![0u32;1+32*(1+6*widths.len())];
    let mut heap=[0u8;32*64];
    let mut spare=heap;
    let mut rng=0xd672_04ca_ea59_911bu64;
    let mut counts=[0u64;11];
    let mut published=0u64;
    let mut committed=0u64;
    let mut sim=Sim::new::<Letters>((),987,Identity::default()).unwrap();
    assert!(gc::gc_world_new(&mut store).unwrap());
    sim.edit(|world| {
        for batch in 0..16384_u32 {
            let mut s=world.staging(32).unwrap();
            assert!(gc::gc_strings_open(&mut store,&mut cells,&mut heap,&mut spare,slots,32).unwrap());
            for op in 0..64 {
                let k=(batch+op*5)%32;
                let expected=s.entity(k);
                let e=gc::gc_staging_entity(&store,k).unwrap();
                assert_eq!((e.index,e.generation),(expected.index,expected.generation));
                let mode=next(&mut rng);
                let mut raw=[0u8;69];
                for chunk in raw[4..68].chunks_exact_mut(8) {
                    chunk.copy_from_slice(&next(&mut rng).to_le_bytes());
                }
                let mut n=(mode>>8) as usize%65;
                let mut size=n+4;
                match mode%10 {
                    0 => size=(mode>>24) as usize%4,
                    1 => n=u32::MAX as usize,
                    2 => n+=1,
                    3 => { size+=1; raw[4..].fill(0); }
                    4 => {}
                    5 => { n=0; size=4; }
                    6 => { n=1; size=6; raw[4]=0xff; }
                    7 => for x in &mut raw[4..] { *x &= 127; },
                    _ => {
                        let mut valid=String::new();
                        for _ in 0..(mode>>10)%17 {
                            let cp=(next(&mut rng)%0x110000) as u32;
                            valid.push(char::from_u32(cp).unwrap_or('\u{fffd}'));
                        }
                        n=valid.len();
                        size=n+4;
                        raw[4..size].copy_from_slice(valid.as_bytes());
                    }
                }
                raw[..4].copy_from_slice(&(n as u32).to_le_bytes());
                let value=&raw[..size];
                let (code,at,msg)=answer(&mut s,Note::ID,k,value);
                let issue=gc::gc_strings_stage(&mut store,&mut cells,&mut heap,&saved,&widths,Note::ID,k,value).unwrap();
                assert_eq!((issue.status,issue.at,issue.column),(code,at,Note::ID),"batch {batch} op {op} {value:?}");
                counts[code as usize]+=1;
                let mut text=[0xff;64];
                let len=gc::gc_strings_reason(issue,&mut text).unwrap() as usize;
                assert_eq!(&text[..len],msg.as_bytes());
                raw.fill(0x5a);
            }
            if batch%8==0 {
                drop(s);
                assert!(gc::gc_staging_cancel(&mut store).unwrap());
                continue;
            }
            let made=s.commit();
            assert!(gc::gc_fixed_commit(&mut store,&mut cells,slots).unwrap());
            for e in made {
                let entity=gc::GcEntity{ index:e.index, generation:e.generation };
                let mut dst=[255;64];
                let len=gc::gc_strings_get(&store,&cells,&heap,slots,slot,entity,&mut dst).unwrap();
                if let Some(value)=world.get::<Note>(e) {
                    assert_eq!(&dst[..len as usize],value.0.as_bytes());
                    published+=1;
                } else {
                    assert_eq!((len,dst),(u32::MAX,[255;64]));
                }
                assert!(world.despawn(e));
                assert!(gc::gc_world_despawn(&mut store,entity).unwrap());
                committed+=1;
            }
            assert!(gc::gc_world_release_breaks(&mut store).unwrap());
        }
    });
    assert_eq!(counts.iter().sum::<u64>(),1048576);
    assert!([0,2,3,4,9,10].iter().all(|i|counts[*i]>0));
    println!("{{\"seed\":\"0xd67204caea59911b\",\"counts\":{counts:?},\"committed\":{committed},\"published\":{published}}}");
}
