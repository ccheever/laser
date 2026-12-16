// Compare reverse-ordered pairs and long equal-key runs to the public
// constructor. A phase sort or an unstable permutation would reorder events.
use exact_game_collide::{Contact, Contacts, Phase};
use exact_game_core::Entity;
mod k { include!(concat!(env!("S"), "/abi/port.rs")); }
mod hit_order;
fn key(e: Entity) -> u64 {
    (u64::from(e.index)<<32) | u64::from(e.generation)
}
fn words(c: &Contact) -> [u64;3] {
    [key(c.low),key(c.high),c.phase as u64]
}
fn main() {
    hit_order::compare();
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
    let mut typed:Vec<_>=events.iter().map(|c|k::CoTransition{
        low:key(c.low),high:key(c.high),phase:c.phase as u64
    }).collect();
    let expected=Contacts::new(events);
    assert_eq!(k::co_transitions(&mut typed,true,false).unwrap(),0);
    assert_eq!(k::co_transitions(&mut typed,false,false).unwrap(),0);
    assert_eq!(typed.len(),expected.iter().count());
    assert_eq!(k::co_contacts(&mut rows,true,false).unwrap(),0);
    assert_eq!(rows.chunks_exact(3).len(),expected.iter().count());
    for (i,(row,reference)) in rows.chunks_exact(3).zip(expected.iter()).enumerate() {
        assert_eq!(row,words(reference),"contact {i}");
        let t=typed[i];
        assert_eq!([t.low,t.high,t.phase],words(reference),"typed contact {i}");
    }
    assert_eq!(k::co_contacts(&mut rows,false,false).unwrap(),0);
    println!("{}",rows.len()/3);
}
