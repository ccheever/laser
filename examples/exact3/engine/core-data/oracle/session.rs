include!(env!("CD_OWNER"));

fn main() {
    let mut s=host::Session::new(2).unwrap();
    for slot in 0..2 {s.create(slot).unwrap();}
    for (id,op,expected) in [(8,0,0),(8,2,0),(8,1,0),(8,1,1),(8,0,2),(2,1,0),
            (8,4,0),(8,3,2),(8,4,1),(8,2,2),(8,0,0),(8,4,1),(2,0,1),(2,4,0),(2,5,u64::MAX)] {
        assert_eq!(s.staged(0,id,op),Ok(expected));
    }
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    assert_eq!(s.open(0,2),Ok(true));
    assert_eq!(s.set(0,0,5,1,u64::MAX),Ok(true));
    assert_eq!(s.first_id(0),Ok(u64::MAX));
    assert_eq!(s.set(0,1,5,1,1u64<<40),Ok(true));
    assert_eq!(s.first_id(0),Ok(1u64<<40));
    assert_eq!(s.first_kind(0),Ok(1));
    s.destroy(0).unwrap();
    s.create(0).unwrap();
    let mut words = [99u64; 5];
    let mut bytes = [99u8; 6];
    assert_eq!(s.read_terminal(0,&mut bytes,&mut words), Ok(false));
    assert_eq!(s.terminal_contains(0,0),Ok(false));
    for id in [0,3,1<<40,u64::MAX] {
        assert_eq!(s.link_terminal(0,id),Ok(true));
        assert_eq!(s.link_terminal(0,id),Ok(false));
    }
    assert_eq!(s.link_terminal(0,2),Ok(false));
    assert_eq!(s.terminal_count(1),Ok(0));
    assert_eq!(s.terminal_count(0),Ok(4));
    let mut rows = [9u64; 4];
    assert_eq!(s.terminal_rows_copy(0,&mut rows[..3]),Ok(false));
    assert_eq!(rows,[9;4]);
    assert_eq!(s.terminal_rows_copy(0,&mut rows),Ok(true));
    assert_eq!(rows,[0,3,1<<40,u64::MAX]);
    for id in [0,1,2,3,4,1<<40,u64::MAX-1,u64::MAX] {
        assert_eq!(s.terminal_contains(0,id),Ok(rows.contains(&id)));
    }
    let hi = (1<<53)+1;
    let text = "é".as_bytes();
    assert_eq!(s.replace_terminal(0,b"a",b"bcd",text,255,hi,u64::MAX),Ok(1));
    assert_eq!(s.replace_terminal(0,b"a",b"bcd",text,255,hi,u64::MAX),Ok(0));
    assert_eq!(s.replace_terminal(0,b"ab",b"cd",text,255,hi,u64::MAX),Ok(1));
    assert_eq!(s.replace_terminal(0,b"",b"",b"",256,0,0),Ok(2));
    for (a,b,c) in [(&[0xc0,0x80][..],&[][..],&[][..]),
                    (&[],&[0xed,0xa0,0x80],&[]), (&[],&[],&[0xf0])] {
        assert_eq!(s.replace_terminal(0,a,b,c,0,0,0),Ok(2));
    }
    assert_eq!(s.sample_len(0),Ok(6));
    assert_eq!(s.read_terminal(1,&mut bytes,&mut words), Ok(false));
    assert_eq!(s.read_terminal(0,&mut bytes[..5],&mut words), Ok(false));
    assert_eq!(s.read_terminal(0,&mut bytes,&mut words[..4]), Ok(false));
    assert_eq!((bytes,words),([99;6],[99;5]));
    assert_eq!(s.read_terminal(0,&mut bytes,&mut words), Ok(true));
    assert_eq!(&bytes,"abcdé".as_bytes());
    assert_eq!(words,[2,2,255,hi,u64::MAX]);
    for (a,b,c,color,log,seq) in [("ax","cd","é",255,hi,u64::MAX),
        ("ax","cy","é",255,hi,u64::MAX),("ax","cy","è",255,hi,u64::MAX),
        ("ax","cy","è",1,hi,u64::MAX),("ax","cy","è",1,0,u64::MAX),
        ("ax","cy","è",1,0,0),("a","xcy","è",1,0,0),("a","x","cyè",1,0,0),
        ("a","x","c",1,0,0),("","","",0,0,0)] {
        for changed in [1,0] {
            assert_eq!(s.replace_terminal(0,a.as_bytes(),b.as_bytes(),c.as_bytes(),color,log,seq),Ok(changed));
        }
        let n=s.sample_len(0).unwrap() as usize;
        assert_eq!(s.read_terminal(0,&mut bytes[..n],&mut words),Ok(true));
        assert_eq!(&bytes[..n],format!("{a}{b}{c}").as_bytes());
        assert_eq!(words,[a.len() as u64,b.len() as u64,color as u64,log,seq]);
    }
    assert_eq!(s.issue(0,5,11,25,0,false),Ok(1));
    assert_eq!(s.ticket_room(0),Ok(u32::MAX-1));
    assert_eq!(s.state(0,1,5),Ok(4));
    assert_eq!(s.install(0),Ok(1));
    assert_eq!(s.state(1,1,5),Ok(4));
    assert_eq!(s.cancel(0,1,5),Ok(true));
    assert_eq!(s.discard(0),Ok(true));
    assert_eq!(s.target(0,1,5),Ok(11));
    assert_eq!(s.take(0,1),Ok(1));
    assert_eq!(s.work(0,1),Ok(25));
    assert_eq!(s.spent(0,1,5,99),Ok(true));
    assert_eq!(s.pending(0),Ok(1));
    assert_eq!(s.failure(0,0,2),Ok(99));
    assert_eq!(s.failure(0,0,0),Ok(11));
    assert_eq!(s.failure(0,0,1),Ok(0));
    assert_eq!(s.failure(0,1,1),Ok(0));
    assert_eq!(s.record_key(0,3,67),Ok(true));
    assert_eq!(s.key_count(0),Ok(1));
    assert_eq!(s.find_key(0,3),Ok(0));
    assert_eq!(s.find_key(0,4),Ok(u32::MAX));
    assert_eq!(s.bytes(0,0),Ok(67));
    assert_eq!(s.region(0,0),Ok(3));
    assert_eq!(s.settled(0),Ok(true));
    assert_eq!(s.pending(0),Ok(0));
    for slot in 0..2 {
        s.destroy(slot).unwrap();
        println!("CD_DESTROYED {slot}");
    }
}
