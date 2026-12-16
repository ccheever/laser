fn aw_generated_keys() -> usize {
    let mut seed=0xa73139u64;
    let mut count=0;
    let mut loans=AwKeyLoans::default();
    let mut empty=crate::k::AwKeys::default();
    assert_eq!(crate::k::aw_keys(&mut empty,&mut Default::default(),&mut [],0,true,false,false).unwrap(),7);
    let long="é".repeat(32769);
    let names=["","jump","swim","é","\0","跳","x","y",&long];
    for batch in 0..128 {
        let mut reference=world(Seed::None);
        for step in 0..32 {
            seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let name=if batch==0 && step<2 {names[8]}else{names[((seed>>32)%8) as usize]};
            let down=step<2 || seed&4!=0;
            let event=AppleDeviceEvent::Action{name:name.to_owned(),down};
            reference.apply_batch(&[(HostTime(0),Message::Device{event,released:false})]);
            match loans.step(&mut Default::default(),name,down,false) {
                Some(InputKind::Pressed(v))=>assert!(down && v==name),
                Some(InputKind::Released(v))=>assert!(!down && v==name),
                _=>unreachable!(),
            }
            assert_eq!(loans.keys.count as usize,reference.held.len());
            for (i,text) in reference.held.iter().enumerate() {
                assert_eq!(loans.rows[i].size,text.len() as u64);
                assert_eq!(loans.bytes[i],text.as_bytes());
            }
            count+=1;
        }
        let mut cursor=Default::default();
        for name in &reference.held {
            let Some(InputKind::Released(v))=loans.step(&mut cursor,"",false,true) else {panic!()};
            assert_eq!(&v,name);
        }
        assert!(loans.step(&mut cursor,"",false,true).is_none());
        assert_eq!(loans.keys.count,0);
    }
    count
}
