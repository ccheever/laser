// Observe public entry points not necessarily exercised by a store-only test.
// One binary links the pinned crate, the other links the adapted workspace.
#![allow(dead_code, unused_imports, unused_macros)]
include!(env!("STORE_TOOLS"));
use std::hash::{DefaultHasher, Hash, Hasher};

fn main() {
    let entity = Entity {
        index: 17,
        generation: u32::MAX,
    };
    let mut writer = Writer::new();
    entity.encode(&mut writer);
    let mut reader = Reader::new(writer.as_bytes());
    let other = Entity::decode(&mut reader).unwrap();
    let mut h = DefaultHasher::new();
    other.hash(&mut h);
    let Shape::Record(shape) = Entity::shape() else {
        unreachable!()
    };
    println!(
        "{} {} {} {} {}",
        Entity::default(),
        other,
        reader.position(),
        h.finish(),
        shape.id
    );

    let mut s = store(512, 577);
    let capture = s.capture();
    let e = s.at(512).unwrap();
    s.require_mut::<Place>(e).0 += 1;
    let stats = s.column_stats();
    for (before, after) in stats.iter().zip(s.column_stats()) {
        println!(
            "{before:?} {} {} {} {:?}",
            before == &after,
            before.occupancy().to_bits(),
            after.copy_amplification().to_bits(),
            after.projected_64_row_bytes()
        );
    }
    drop(capture);
    let a = Work::default();
    let b = Work::default();
    a.inject(Fault::MatchDropsRow);
    a.copy_mode(&b);
    let p = PresentWork::default();
    let mut q = p;
    q.gathered = 1;
    println!(
        "{} {} {}",
        b.fault(Fault::MatchDropsRow),
        p == PresentWork::default(),
        p == q
    );
}
