    // Exercise every new scalar shape over the same ordinal stream.
    // The Rust world is independent and runs its real stage and commit.
    #[allow(dead_code, unused_imports)]
    mod gc {
        include!(env!("GC_ABI"));
    }

    fn next(r: &mut u64) -> u64 {
        *r ^= *r << 13;
        *r ^= *r >> 7;
        *r ^= *r << 17;
        *r
    }

    pub fn run() {
        use exact_game_core::data::DecodeError;
        let mut sim = Sim::new::<Columns>((), 7, Identity::default()).unwrap();
        let mut store = [0u32; 6 + 34*32];
        let mut cells = [0u32; 32*(1+6*9)];
        let saved: Vec<u64> = std::fs::read_to_string("saved.txt").unwrap().split_whitespace()
            .map(|w| w.parse().unwrap()).collect();
        let mut widths = [0u8;9];
        let kinds = [(Wind::ID,4), (Weight::ID,8), (Stable::ID,1)];
        let mut slots = [0u32;3];
        for (i,(id, width)) in kinds.iter().enumerate() {
            let triple = saved.chunks_exact(3).find(|row| row[0]==*id).unwrap();
            assert_eq!(triple[2], 1);
            slots[i] = triple[1] as u32;
            widths[slots[i] as usize] = *width;
        }
        let mut random=0xf058_8726_4cc1_008d;
        let mut counts = [[0u64;8];3];
        let mut committed = 0u64;
        let mut published = 0u64;
        assert!(gc::gc_world_new(&mut store).unwrap());
        sim.edit(|world| {
            for batch in 0..16384_u32 {
                let mut s = world.staging(32).unwrap();
                assert!(gc::gc_fixed_open(&mut store,&mut cells,9,32).unwrap());
                for operation in 0..64 {
                    let k = (operation*7 + batch)%32;
                    let rust = s.entity(k);
                    let predicted = gc::gc_staging_entity(&store,k).unwrap();
                    assert_eq!((predicted.index,predicted.generation), (rust.index,rust.generation));
                    let start = (next(&mut random)%3) as usize;
                    for offset in 0..3 {
                        let j = (start+offset)%3;
                        let (id, width) = kinds[j];
                        let width = width as usize;
                        let mut bytes = [0u8;9];
                        bytes[..8].copy_from_slice(&next(&mut random).to_le_bytes());
                        let sample = next(&mut random);
                        if j==2 && sample&8!=0 { bytes[0]&=1; }
                        let n = match sample%8 {
                            0 => 0, 1 => width-1, 2 => width+1, 3 => (sample>>16) as usize%10,
                            _ => width,
                        };
                        let value = &bytes[..n];
                        let expected = match s.stage(id,k,value) {
                            Ok(()) => (0,0),
                            Err(Unstaged::Row(DecodeError::End{at})) => (2,at as u32),
                            Err(Unstaged::Row(DecodeError::Invalid{at,what:"the end of the value"})) => (3,at as u32),
                            Err(Unstaged::Row(DecodeError::Invalid{at,what:"a row staged once"})) => (4,at as u32),
                            Err(Unstaged::Row(DecodeError::Invalid{at,what:"a bool"})) => (7,at as u32),
                            other => panic!("batch {batch} k {k} id {id} {value:?}: {other:?}"),
                        };
                        let got=gc::gc_fixed_stage(&mut store,&mut cells,&saved,&widths,id,k,value).unwrap();
                        assert_eq!((got.status,got.at,got.column),(expected.0,expected.1,id),
                            "batch {batch} operation {operation} k {k} id {id} {value:?}");
                        counts[j][got.status as usize]+=1;
                    }
                }
                if batch%8==0 {
                    drop(s);
                    assert!(gc::gc_staging_cancel(&mut store).unwrap());
                    continue;
                }
                let made = s.commit();
                assert!(gc::gc_fixed_commit(&mut store,&mut cells,9).unwrap());
                for e in made {
                    let entity = gc::GcEntity{ index:e.index, generation:e.generation };
                    let values = [
                        world.get::<Wind>(e).map(|r|u64::from(r.0)),
                        world.get::<Weight>(e).map(|r|r.0),
                        world.get::<Stable>(e).map(|r|u64::from(r.0)),
                    ];
                    for (j,expected) in values.iter().enumerate() {
                        let mut dst=[u32::MAX;2];
                        let w=gc::gc_fixed_get(&store,&cells,9,slots[j],entity,&mut dst).unwrap();
                        if let Some(value) = expected {
                            assert_eq!(w,u32::from(kinds[j].1));
                            assert_eq!(u64::from(dst[0])|(u64::from(dst[1])<<32),*value);
                            published+=1;
                        } else {
                            assert_eq!((w,dst),(0,[u32::MAX;2]));
                        }
                    }
                    assert!(world.despawn(e));
                    assert!(gc::gc_world_despawn(&mut store,entity).unwrap());
                    committed+=1;
                }
                assert!(gc::gc_world_release_breaks(&mut store).unwrap());
            }
        });
        for row in counts {
            assert_eq!(row.iter().sum::<u64>(),1048576);
            assert!([0,2,3,4].iter().all(|i| row[*i]>0));
        }
        assert!(counts[2][7]>0);
        println!("{{\"seed\":\"0xf05887264cc1008d\",\"counts\":{counts:?},\"committed\":{committed},\"published\":{published}}}");
    }
}
fn main() { stage_columns::run() }
