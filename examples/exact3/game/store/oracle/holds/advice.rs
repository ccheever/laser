#![allow(unused_imports)]
include!(env!("STORE_FALLBACK"));

fn observe(door: u32, reading: bool, flags: u32, n: u32, call: impl FnOnce(&Store, Entity)) {
    let mut s = store(64);
    let es: Vec<_> = (0..=n).map(|i| s.spawn((Source(i), Tag(i)))).collect();
    let e = es[n as usize];
    s.despawn(e);
    let e = s.spawn((Source(n), Tag(n)));
    let panic = catch_unwind(AssertUnwindSafe(|| call(&s, e))).expect_err("missing refusal");
    let text = panic.downcast::<String>().unwrap();
    // Normalize only the host locations, which change with the checkout.
    let normalized = if door >= 3 {
        format!(
            "{} (the query at here)",
            text.rsplit_once(" (the query at ").unwrap().0
        )
    } else {
        let prefix = text.rsplit_once(", and this is at ").unwrap().0;
        let (left, held) = prefix.rsplit_once(" holds `").unwrap();
        let (left, _) = left.rsplit_once(" at ").unwrap();
        format!("{left} at there holds `{held}, and this is at here)")
    };
    let index = if door == 0 { e.index } else { 0 };
    let generation = if door == 0 { e.generation } else { 0 };
    let tags = include_str!(concat!(
        env!("LANE_ROOT"),
        "/rust/game/store/src/refusal.rs"
    ));
    let row = match (door, reading) {
        (0, true) => "read_through",
        (0, false) => "held_through",
        (1, _) => "queries_through",
        (2, _) => "read_whole",
        (3, _) => "own_query",
        _ => "own_without",
    };
    let code = tags
        .lines()
        .find(|line| line.trim_start().starts_with(&format!("{row}(read_id:")))
        .unwrap()
        .split_once("= \"")
        .unwrap()
        .1
        .split_once('"')
        .unwrap()
        .0;
    let receipt = exact_game_data::refusal::Refusal {
        code,
        arguments: vec![
            DerivedVal::ID.into(),
            "DerivedVal".into(),
            Source::ID.into(),
            "Source".into(),
            index.into(),
            generation.into(),
        ],
    };
    let mut bytes = Vec::new();
    receipt
        .write(|chunk| {
            bytes.extend_from_slice(chunk);
            Ok::<_, ()>(())
        })
        .unwrap();
    super::emit(
        "advice",
        &[
            door.into(),
            reading as u64,
            flags.into(),
            index.into(),
            generation.into(),
            DerivedVal::ID,
            Source::ID,
            normalized.len() as u64,
            fnv1a(normalized.as_bytes()),
            bytes.len() as u64,
            fnv1a(&bytes),
        ],
    );
}

pub fn trace() {
    observe(3, false, 0, 0, |s, _| {
        s.query::<&mut Source>()
            .with::<DerivedVal>()
            .for_each(|_| {})
    });
    observe(4, false, 0, 0, |s, _| {
        s.query::<&mut Source>()
            .without::<DerivedVal>()
            .for_each(|_| {})
    });
    for i in [0, 17, 123] {
        observe(0, true, 4, i, |s, e| {
            let _hold = s.get_mut::<Source>(e);
            drop(s.get::<DerivedVal>(e));
        });
        observe(0, false, 0, i, |s, e| {
            let _hold = s.get::<DerivedVal>(e);
            drop(s.get_mut::<Source>(e));
        });
    }
    observe(2, true, 4, 0, |s, e| {
        let _hold = s.get_mut::<Source>(e);
        drop(s.pages::<DerivedVal>());
    });
    observe(1, true, 5, 0, |s, _| {
        s.query::<&mut Source>()
            .for_each(|_| s.query::<&DerivedVal>().for_each(|_| {}))
    });
    observe(1, true, 7, 0, |s, _| {
        s.query::<&mut Source>()
            .for_each_run(|_, _| s.query::<&DerivedVal>().for_each(|_| {}))
    });
    observe(1, false, 3, 0, |s, _| {
        let _hold = s.pages::<DerivedVal>();
        s.query::<&mut Source>().for_each(|_| {});
    });
}
