include!(env!("CD_OWNER"));

fn main() {
    let mut s=host::Session::new(2).unwrap();
    for slot in 0..2 {s.create(slot).unwrap();}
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
