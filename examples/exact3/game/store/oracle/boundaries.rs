// Observe public entry points not necessarily exercised by a store-only test.
// One binary links the pinned crate, the other links the adapted workspace.
#![allow(dead_code, unused_imports, unused_macros)]
include!(env!("STORE_TOOLS"));
use std::hash::{DefaultHasher, Hash, Hasher};

include!(env!("STORE_GROUPS"));

fn main() {
    observe_groups();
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

    println!("{shape:?}");
    // Cross two registration loan boundaries, preserving the earliest match.
    let mut bases: Vec<_> = (0..=65_u32)
        .map(|i| (exact_game_store::ListId(u64::from(i)), i * 17))
        .collect();
    bases.push((exact_game_store::ListId(32), u32::MAX));
    for id in [0, 31, 32, 33, 63, 64, 65] {
        println!(
            "{}",
            exact_game_store::listed_slot(&bases, exact_game_store::ListId(id), 9, "Place")
        );
    }
    // Compare the two public diagnostics without emitting paths or locations.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for (length, id, index) in [(0, 0, 0), (32, 32, 0), (67, 66, 4), (67, 65, u32::MAX)] {
        let error = std::panic::catch_unwind(|| {
            exact_game_store::listed_slot(
                &bases[..length],
                exact_game_store::ListId(id),
                index,
                "Place",
            )
        })
        .unwrap_err();
        let message = error
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| error.downcast_ref::<&str>().copied())
            .unwrap();
        println!("{message}");
    }
    std::panic::set_hook(hook);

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
