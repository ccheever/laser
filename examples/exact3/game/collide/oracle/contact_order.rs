// Compare reverse-ordered pairs and long equal-key runs to the public
// constructor. A phase sort or an unstable permutation would reorder events.
use exact_game_collide::{Contact, Contacts, Phase};
use exact_game_core::Entity;
mod k { include!(concat!(env!("S"), "/abi/port.rs")); }
fn key(e: Entity) -> u64 {
    (u64::from(e.index)<<32) | u64::from(e.generation)
}
fn words(c: &Contact) -> [u64;3] {
    [key(c.low),key(c.high),c.phase as u64]
}
fn main() {
    let mut events=Vec::new();
    for round in 0..8 {
        for i in (0..8192).rev() {
            let low=Entity{index:i/4,generation:i%4};
            let high=Entity{index:i+8192,generation:0};
            let phase=if (i+round)%2==0 { Phase::Ended } else { Phase::Began };
            events.push(Contact::new(low,high,phase));
        }
    }
    let mut rows:Vec<u64>=events.iter().flat_map(words).collect();
    let expected=Contacts::new(events);
    assert_eq!(k::co_contacts(&mut rows,true,false).unwrap(),0);
    assert_eq!(rows.chunks_exact(3).len(),expected.iter().count());
    for (i,(row,reference)) in rows.chunks_exact(3).zip(expected.iter()).enumerate() {
        assert_eq!(row,words(reference),"contact {i}");
    }
    assert_eq!(k::co_contacts(&mut rows,false,false).unwrap(),0);
    println!("{}",rows.len()/3);
}
