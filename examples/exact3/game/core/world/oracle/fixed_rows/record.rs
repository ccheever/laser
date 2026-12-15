    fn answer(s: &mut Staging<'_>, id: u64, k: u32, bytes: &[u8], text: &mut String) -> (u32,u32) {
        use exact_game_core::data::DecodeError;
        use std::panic::{catch_unwind, AssertUnwindSafe};
        let result=catch_unwind(AssertUnwindSafe(||s.stage(id,k,bytes)));
        if let Ok(Err(Unstaged::Row(e)))=&result { *text=e.to_string(); }
        match result {
            Ok(Ok(())) => (0,0),
            Ok(Err(Unstaged::Column(actual))) => { assert_eq!(actual,id); (1,0) },
            Ok(Err(Unstaged::Row(DecodeError::End{at}))) => (2,at as u32),
            Ok(Err(Unstaged::Row(DecodeError::Invalid{at,what:"the end of the value"}))) => (3,at as u32),
            Ok(Err(Unstaged::Row(DecodeError::Invalid{at,what:"a row staged once"}))) => (4,at as u32),
            Ok(Err(Unstaged::Row(DecodeError::Invalid{at,what:"a bool"}))) => (7,at as u32),
            Err(payload) => {
                let why = payload.downcast_ref::<String>().map(String::as_str)
                    .or_else(||payload.downcast_ref::<&str>().copied()).unwrap();
                assert!(why.contains("a row of an entity past the batch"), "{why}");
                *text=why.to_owned();
                (5,0)
            }
            other => panic!("{other:?}"),
        }
    }

    pub fn run() {
        let saved: Vec<u64> = std::fs::read_to_string("saved.txt").unwrap().split_whitespace()
            .map(|w| w.parse().unwrap()).collect();
        assert_eq!(saved.len(),18);
        let mut tape = Vec::new();
        for word in &saved { tape.extend(word.to_le_bytes()); }
        for (id,width) in [(Wind::ID,4u8),(Weight::ID,8),(Stable::ID,1)] {
            let triple = saved.chunks_exact(3).find(|row| row[0]==id).unwrap();
            assert_eq!(triple[2],1);
            tape.extend([triple[1] as u8,width]);
        }
        let mut sim = Sim::new::<Columns>((),7,Identity::default()).unwrap();
        let mut calls = 0;
        sim.edit(|world| {
            for round in 0..3 {
                let mut s=world.staging(3).unwrap();
                for k in 0..3 {
                    let e = s.entity(k);
                    tape.extend(e.index.to_le_bytes());
                    tape.extend(e.generation.to_le_bytes());
                }
                let mut requests = Vec::new();
                if round==0 {
                    requests.push((Stable::ID,0,vec![1]));
                    requests.push((Wind::ID,1,vec![37,22,49,10]));
                } else if round==1 {
                    requests.push((Label::ID,u32::MAX,vec![]));
                    requests.push((WorldPose::ID,u32::MAX,vec![]));
                    requests.push((Stable::ID,3,vec![]));
                    for (id,bytes) in [
                        (Weight::ID,encode(&Weight(0xf1a9_32e0_8591_87e1))),
                        (Wind::ID,encode(&Wind(0x5678_1234))),
                        (Stable::ID,encode(&Stable(true))),
                        (Transform::ID,encode(&Transform(exact_game_core::math::Pose::IDENTITY))),
                    ] {
                        for i in 0..bytes.len() { requests.push((id,2,bytes[..i].to_vec())); }
                        let mut long=bytes.clone();
                        long.push(1);
                        requests.push((id,2,long));
                        if id==Stable::ID {
                            requests.push((id,2,vec![2]));
                            requests.push((id,2,vec![255,0]));
                        }
                        requests.push((id,2,bytes));
                        requests.push((id,2,vec![]));
                    }
                    requests.push((Stable::ID,1,vec![0]));
                    requests.push((Weight::ID,0,encode(&Weight(1<<47))));
                } else {
                    requests.push((Wind::ID,0,encode(&Wind(99))));
                }
                tape.extend((requests.len() as u32).to_le_bytes());
                calls += requests.len();
                for (id,k,value) in requests {
                    let mut text=String::new();
                    let (status,at)=answer(&mut s,id,k,&value,&mut text);
                    tape.extend(id.to_le_bytes());
                    tape.extend(k.to_le_bytes());
                    tape.extend([status as u8,at as u8,value.len() as u8]);
                    tape.extend(value);
                    tape.push(u8::try_from(text.len()).unwrap());
                    tape.extend(text.as_bytes());
                }
                assert_eq!(s.world().len(),0);
                if round==0 {
                    drop(s);
                    continue;
                }
                let made=s.commit();
                for &e in &made {
                    let values=[
                        world.get::<Wind>(e).map(|v|u64::from(v.0)),
                        world.get::<Weight>(e).map(|v|v.0),
                        world.get::<Stable>(e).map(|v|u64::from(v.0)),
                    ];
                    for value in values {
                        tape.push(value.is_some() as u8);
                        tape.extend(value.unwrap_or_default().to_le_bytes());
                    }
                    let pose = world.get::<Transform>(e);
                    tape.push(pose.is_some() as u8);
                    if let Some(t)=pose { tape.extend(encode(&*t)); }
                }
                for e in made { assert!(world.despawn(e)); }
            }
        });
        println!("Rust recorded {calls} attempts and {} bytes", tape.len());
        std::fs::write("rows.bin", tape).unwrap();
    }
}
fn main() { stage_columns::run() }
