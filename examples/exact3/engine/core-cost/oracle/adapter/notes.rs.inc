pub fn schedule<E: Engine>(e: E, name: &str, n: usize) -> Run {
    let mut ops = [0; 16];
    let len = crate::k::cc_schedule(name.as_bytes(), &mut ops).unwrap();
    assert_ne!(len, u32::MAX, "no schedule {name}");
    let mut d = Driver::new(e);
    for &op in &ops[..len as usize] {
        let (mut target,mut payload)=([0;32],[0;64]);
        let action=crate::k::cc_action(op,&mut target,&mut payload).unwrap();
        assert_ne!(action,u64::MAX);
        let arg=std::str::from_utf8(&target[..(action>>8 & 255) as usize]).unwrap();
        let data=&payload[..(action>>32) as usize];
        let tag=action as u8;
        match tag {
            1=>d.open(arg),
            2..=4=>d.event(tag.into(),arg,std::str::from_utf8(data).unwrap()),
            5..=7=>d.reply(arg,Answer::Ok(&list(n,tag==6)),tag==7),
            8=>d.reply(arg,Answer::Ok(data),false),
            9=>d.reply(arg,Answer::Status((action>>16) as u16),false),
            10=>d.reply(arg,Answer::Failed(FailureKind::Network),false),
            _=>panic!(),
        }
    }
    d.finish()
}
