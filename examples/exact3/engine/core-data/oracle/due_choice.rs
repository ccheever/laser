
#[test]
fn cd_generated_due_choice() {
    const SPECIAL: [u64;10]=[0,1<<63,1,(1<<63)+1,0x7ff0000000000000,0xfff0000000000000,
                            0x7ff8000000000000,0xfff8000000000000,0x7ff0000000000001,u64::MAX];
    let mut data=cd_empty_data();
    data.due=mutations::Deadlines::new(1);
    data.polls=Some(Box::new(polls::Samples{entries:vec![polls::Entry {
        resource:2,ty:TypesId(0),period:10.,next_ms:0.,seq:0,marker:None,value:Value::NONE,
    }]}));
    let mut seed=0x45a114f3bc4488b5u64;
    let mut wins=0;
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let a=if i<1000 {SPECIAL[i%10]} else {seed};
        let b=if i<1000 {SPECIAL[(i/10)%10]} else if i%7==0 {seed} else {seed.rotate_left(19)};
        let id=(seed>>12) as usize;
        let kind=(i/100)%6;
        let key=match kind {
            0=>None,1=>Some(Due::Then(id)),2=>Some(Due::Queue(id)),3=>Some(Due::Timer(id)),
            4=>Some(Due::Poll(id)),_=>Some(Due::LiveTime),
        };
        data.due.set(0,key.map(|k|(a,k)));
        data.polls.as_mut().unwrap().entries[0].next_ms=f64::from_bits(b);
        let expected=Book::due(&data).map(|(ms,k)|(ms.to_bits(),k));
        let p=data.polls.as_ref().unwrap().due().map(|(ms,k)|(ms.to_bits(),k));
        let which=k::cd_due_choice(a,kind as u32,id as u64,p.is_some(),b,0).unwrap();
        let got=match which {0=>None,1=>key.map(|k|(a,k)),2=>p,_=>panic!()};
        assert_eq!(got,expected,"choice {i}");
        wins+=usize::from(which==2);
    }
    println!("GENERATED due_choice 1000000 {wins}");
}
