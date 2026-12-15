use exact_game_core::data::encode;
fn main() {
    let (saved,widths)=schema();
    assert_eq!((saved.len(),widths.len()),(12,7));
    let mut tape=Vec::new();
    for word in saved { tape.extend(word.to_le_bytes()); }
    tape.extend(widths);
    let mut calls=0;
    let mut sim=Sim::new::<Letters>((),987,Identity::default()).unwrap();
    sim.edit(|world| {
        let good=encode(&Note("λ\0葉🚋".into()));
        let mut trials=vec![(WorldPose::ID,u32::MAX,vec![]),(u64::MAX,u32::MAX,vec![])];
        for i in 0..good.len() { trials.push((Note::ID,0,good[..i].to_vec())); }
        for bad in [&[0xc0,0x80][..],&[0xed,0xa0,0x80],&[0xf4,0x90,0x80,0x80],&[0x80],&[0xf0,0x90]] {
            let mut raw=(bad.len() as u32).to_le_bytes().to_vec();
            raw.extend(bad);
            raw.push(0);
            trials.push((Note::ID,0,raw));
        }
        trials.push((Note::ID,0,vec![255;4]));
        trials.push((Note::ID,0,[&good[..],&[1]].concat()));
        trials.push((Note::ID,0,good));
        trials.push((Note::ID,0,vec![]));
        trials.push((Note::ID,1,encode(&Note(String::new()))));
        trials.push((Score::ID,2,encode(&Score(0x219fd85a))));
        trials.push((Note::ID,3,encode(&Note("set".into()))));
        let mut s=world.staging(4).unwrap();
        tape.extend((trials.len() as u32).to_le_bytes());
        for (id,k,value) in trials {
            let (status,at,reason)=answer(&mut s,id,k,&value);
            tape.extend(id.to_le_bytes());
            tape.extend(k.to_le_bytes());
            tape.extend([status as u8,at as u8,value.len() as u8,reason.len() as u8]);
            tape.extend(value);
            tape.extend(reason.as_bytes());
            calls+=1;
        }
        assert_eq!(s.world().len(),0);
        for e in s.commit() {
            if let Some(v)=world.get::<Note>(e) {
                tape.push(v.0.len() as u8);
                tape.extend(v.0.as_bytes());
            } else { tape.push(255); }
            tape.extend(world.get::<Score>(e).map(|v|v.0).unwrap_or_default().to_le_bytes());
        }
    });
    println!("Rust recorded {calls} attempts and {} bytes", tape.len());
    std::fs::write("rows.bin",tape).unwrap();
}
