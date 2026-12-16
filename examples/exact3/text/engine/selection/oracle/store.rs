// Native lifetime and publication checks. All allocation goes through K.
use te_selection::host::Session;
fn open() -> Session {
    let mut s=Session::new(1).unwrap();
    s.create(0).unwrap();
    s
}
fn main() {
    let mut s=open();
    assert!(!s.any(0).unwrap());
    assert_eq!(s.seal(0).unwrap(),0);
    assert_eq!(s.choice(0,0).unwrap(),u32::MAX);
    assert!(!s.push(0,u32::MAX,false).unwrap());
    assert_eq!(s.choice(0,u32::MAX).unwrap(),u32::MAX);
    assert!(!s.candidate(0,u32::MAX,4,false).unwrap());
    assert!(!s.candidate(0,0,u32::MAX,true).unwrap());
    assert!(s.candidate(0,u32::MAX,3,false).unwrap());
    assert_eq!(s.count(0).unwrap(),0);
    assert_eq!(s.measure(0,u32::MAX,0,false).unwrap(),0);
    assert_eq!(s.measure(0,0,0,true).unwrap(),0);
    assert_eq!(s.output(0,u32::MAX).unwrap(),0);
    assert_eq!(s.prefix(0,u32::MAX).unwrap(),u32::MAX);
    assert!(s.push(0,u32::MAX-1,true).unwrap());
    assert!(!s.push(0,u32::MAX,true).unwrap());
    assert_eq!(s.seal(0).unwrap(),1);
    assert_eq!(s.choice(0,0).unwrap(),u32::MAX-1);
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert!(s.push(0,1,true).unwrap());
    assert!(s.any(0).unwrap());
    assert!(s.push(0,2,true).unwrap());
    assert!(!s.push(0,2,true).unwrap());
    assert!(s.push(0,3,false).unwrap());
    assert!(s.push(0,4,true).unwrap());
    assert!(s.push(0,5,false).unwrap());
    assert_eq!(s.seal(0).unwrap(),2);
    assert_eq!(s.seal(0).unwrap(),0);
    assert!(!s.push(0,6,false).unwrap());
    assert_eq!(s.choice(0,0).unwrap(),3);
    assert_eq!(s.choice(0,1).unwrap(),5);
    assert_eq!(s.choice(0,2).unwrap(),u32::MAX);
    assert_eq!(s.earlier(0).unwrap(),2);
    assert!(s.switch_queue(0).unwrap());
    assert_eq!(s.choice(0,0).unwrap(),1);
    assert_eq!(s.choice(0,1).unwrap(),2);
    assert_eq!(s.choice(0,2).unwrap(),u32::MAX);
    assert_eq!(s.earlier(0).unwrap(),0);
    assert!(!s.switch_queue(0).unwrap());
    s.destroy(0).unwrap();
    assert!(s.any(0).is_err());
    s.create(0).unwrap();
    assert!(!s.any(0).unwrap());
    assert!(s.push(0,0,true).unwrap());
    assert_eq!(s.seal(0).unwrap(),1);
    assert_eq!(s.choice(0,0).unwrap(),0);
    assert!(!s.switch_queue(0).unwrap());
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert!(s.push(0,0,false).unwrap());
    assert!(s.any(0).unwrap());
    assert_eq!(s.seal(0).unwrap(),1);
    assert!(!s.switch_queue(0).unwrap());
    assert_eq!(s.ask(0,1).unwrap(),2);
    assert!(s.interval(0,5,6).unwrap());
    assert!(s.interval(0,2,5).unwrap());
    assert_eq!(s.ask(0,3).unwrap(),1);
    assert!(s.reply(0,true).unwrap());
    assert_eq!(s.position(0).unwrap(),0);
    assert!(!s.reply(0,false).unwrap());
    assert_eq!(s.ask(0,3).unwrap(),1);
    assert!(s.reply(0,false).unwrap());
    assert_eq!(s.position(0).unwrap(),1);
    assert_eq!(s.ask(0,3).unwrap(),0);
    assert_eq!(s.ask(0,4).unwrap(),1);
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert!(!s.reply(0,true).unwrap());
    assert!(s.line(0,4).unwrap());
    assert!(s.line(0,8).unwrap());
    assert_eq!(s.endpoint(0,0).unwrap(),0);
    assert!(s.candidate(0,1,2,true).unwrap());
    assert!(s.candidate(0,2,0,false).unwrap());
    assert_eq!(s.count(0).unwrap(),0);
    assert!(s.candidate(0,4,2,true).unwrap());
    assert!(!s.candidate(0,4,1,true).unwrap());
    assert!(s.candidate(0,5,1,true).unwrap());
    assert!(!s.candidate(0,6,4,true).unwrap());
    assert!(s.candidate(0,8,3,true).unwrap());
    assert_eq!(s.count(0).unwrap(),3);
    assert_eq!(s.endpoint(0,0).unwrap(),1);
    assert_eq!(s.endpoint(0,1).unwrap(),3);
    assert_eq!(s.endpoint(0,2).unwrap(),0);
    let mut row=[0;3];
    assert!(!s.read(0,0,&mut row).unwrap());
    assert!(!s.read(0,1,&mut row[..2]).unwrap());
    assert!(!s.read(0,4,&mut row).unwrap());
    for (i,expected) in [[4,2,0],[5,1,1],[8,3,1]].into_iter().enumerate() {
        assert!(s.read(0,i as u32+1,&mut row).unwrap());
        assert_eq!(row,expected);
        assert_eq!(s.prefix(0,i as u32+1).unwrap(),row[2]);
    }
    assert_eq!(s.prefix(0,0).unwrap(),0);
    assert_eq!(s.prefix(0,4).unwrap(),u32::MAX);
    assert_eq!(s.measure(0,0,4,false).unwrap(),0);
    assert_eq!(s.measure(0,0,u32::MAX,true).unwrap(),0);
    assert_eq!(s.measure(0,3,2,true).unwrap(),0);
    assert_eq!(s.measure(0,1,3,false).unwrap(),2);
    assert_eq!(s.measure(0,2,2,false).unwrap(),0);
    assert_eq!(s.measure(0,0,3,false).unwrap(),2);
    assert_eq!(s.measure(0,0,2,true).unwrap(),0);
    assert_eq!(s.measure(0,0,2,false).unwrap(),1);
    assert!(!s.select(0,1).unwrap());
    assert_eq!(s.measure(0,0,2,false).unwrap(),1);
    assert_eq!(s.measure(0,1,2,false).unwrap(),0);
    assert_eq!(s.measure(0,0,1,true).unwrap(),0);
    assert_eq!(s.measure(0,0,2,true).unwrap(),1);
    assert_eq!(s.measure(0,2,3,false).unwrap(),1);
    assert_eq!(s.measure(0,2,3,true).unwrap(),1);
    assert!(!s.valid(0).unwrap());
    assert!(!s.select(0,0).unwrap());
    assert!(s.select(0,1).unwrap());
    assert!(!s.select(0,1).unwrap());
    assert!(s.select(0,3).unwrap());
    assert!(s.valid(0).unwrap());
    assert_eq!(s.output(0,0).unwrap(),1);
    assert_eq!(s.output(0,1).unwrap(),3);
    assert_eq!(s.output(0,2).unwrap(),0);
    let data=include_bytes!("choices.bin");
    let words:Vec<_>=data.chunks_exact(4).map(|b|u32::from_le_bytes(b.try_into().unwrap())).collect();
    let mut pos=0;
    let mut n=0;
    while pos<words.len() {
        let end=pos+1+words[pos] as usize;
        let r=&words[pos+1..end];
        pos=end;
        s.destroy(0).unwrap();
        s.create(0).unwrap();
        if r[0]==99 {
            if r[3]!=0 { assert!(s.line(0,1).unwrap()); }
            assert!(s.candidate(0,1,r[1],r[2]!=0).unwrap());
            assert_eq!(s.count(0).unwrap(),u32::from(r[4]!=0));
            let count=s.count(0).unwrap(); assert_eq!(s.prefix(0,count).unwrap(),u32::from(r[4]==2));
        } else {
            for i in 0..r[0] { assert!(s.line(0,i+1).unwrap()); }
            for i in 0..r[1] { assert!(s.candidate(0,i+1,0,true).unwrap()); }
            let valid=r[3..].iter().all(|&v|s.select(0,v).unwrap()) && s.valid(0).unwrap();
            assert_eq!(valid,r[2]!=0);
        }
        n+=1;
    }
    println!("{n}");
}
