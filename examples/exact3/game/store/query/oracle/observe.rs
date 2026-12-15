#![allow(dead_code, unused_imports, unused_macros)]
include!(env!("STORE_TOOLS"));
use std::panic::{catch_unwind, AssertUnwindSafe};

fn problem(err: Box<dyn std::any::Any + Send>) -> String {
    err.downcast_ref::<String>()
        .cloned()
        .or_else(|| err.downcast_ref::<&str>().map(|m| m.to_string()))
        .unwrap()
}
mod plans {
    include!(env!("STORE_FALLBACK_CONTRACT"));

    pub fn observe() {
        let mut s = bound();
        s.spawn(Src(10));
        for op in 0..8 {
            let result = catch_unwind(AssertUnwindSafe(|| match op {
                0 => s.query::<&mut Src>().for_each(|_| {}),
                1 => s.query::<&mut Src>().with::<Dst>().for_each(|_| {}),
                2 => s.query::<&mut Src>().without::<Dst>().for_each(|_| {}),
                3 => s
                    .query::<(&mut Src, Option<&Dst>)>()
                    .without::<Dst>()
                    .for_each(|_| {}),
                4 => s.query::<(Option<&Dst>, &mut Src)>().for_each(|_| {}),
                5 => s
                    .query::<&Dst>()
                    .with::<Src>()
                    .with::<Src>()
                    .with::<Src>()
                    .with::<Src>()
                    .for_each(|_| {}),
                6 => s
                    .query::<&Dst>()
                    .with::<Src>()
                    .with::<Src>()
                    .with::<Src>()
                    .with::<Src>()
                    .with::<Src>()
                    .for_each(|_| {}),
                _ => s.query::<Option<&Dst>>().for_each(|_| {}),
            }));
            let code = match result {
                Ok(()) => 0,
                Err(err) => {
                    let msg = super::problem(err);
                    if msg.contains("writes nothing") {
                        2
                    } else if msg.contains("second query") {
                        1
                    } else if msg.contains("at most four") {
                        3
                    } else if msg.contains("one term that is not optional") {
                        4
                    } else {
                        panic!("{msg}")
                    }
                }
            };
            println!("planops,{op},{code}");
        }
    }
}
pub fn observe() {
    let mut s = store(64, 5);
    let old = s.at(4).unwrap();
    s.remove::<Place>(s.at(3).unwrap());
    s.despawn(old);
    let new = s.spawn(Place(4));
    assert_eq!(new.index, old.index);
    let capture = s.capture();
    // Establish the ordinary path before suppressing expected refusals.
    s.for_each_with::<Place>(|_, _, other| {
        let _ = other.iter().count();
    });
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    s.for_each_with::<Place>(|held, mut row, other| {
        row.0 += 10;
        let seen: Vec<_> = other.iter().map(|(e, p)| (e.index, p.0)).collect();
        for target in [
            s.at(0).unwrap(),
            s.at(1).unwrap(),
            s.at(2).unwrap(),
            s.at(3).unwrap(),
            old,
            new,
            Entity {
                index: 5,
                generation: 0,
            },
        ] {
            let value = match catch_unwind(AssertUnwindSafe(|| other.get(target))) {
                Ok(x) => x.map_or(u32::MAX, |p| p.0),
                Err(err) => {
                    assert_eq!(
                        problem(err),
                        "the reader cannot copy the current row; read it through the writer"
                    );
                    461
                }
            };
            let listed = seen
                .iter()
                .find(|(i, _)| *i == target.index)
                .map_or(u32::MAX, |(_, v)| *v);
            println!(
                "lendops,{},{},{},{},{value},{listed}",
                held.index, held.generation, target.index, target.generation
            );
        }
    });
    drop(capture);
    plans::observe();
    std::panic::set_hook(hook);
}
