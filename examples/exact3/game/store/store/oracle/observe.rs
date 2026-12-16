#![allow(dead_code, unused_imports, unused_macros)]
use exact_game_store::*;
mod poison_cases {
    include!(env!("STORE_POISON"));
    pub fn observe() {
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        for seed in [false, true] {
            let (s, _capture, _before) = despawned_through_a_panic(seed);
            let active = s.poisoned().is_some();
            let refused = a_clone_that_catches_its_refusal_poisons_the_store(
                seed.then_some(Fault::ReturnClearsPoison),
            )
            .is_ok();
            println!(
                "poisoned,{},{},{}",
                seed as u32, active as u32, refused as u32
            );
        }
        std::panic::set_hook(hook);
    }
}
mod lifecycle_cases {
    include!(env!("STORE_LIFECYCLE"));
    pub fn answer(seed: bool) -> bool {
        match lifecycle(seed) {
            Ok(()) => true,
            Err("death missing") => false,
            Err(s) => panic!("{s}"),
        }
    }
}
fn marks(s: &Store, since: Revision, rows: usize, seed: bool, stage: u32) {
    let marked: Vec<_> = s.marked_entities(since).collect();
    for (i, (index, entity)) in marked.iter().enumerate() {
        assert_eq!(*index, i as u32);
        if i == 0 && stage != 1 {
            assert_eq!(entity.unwrap().index, 0);
        } else {
            assert!(entity.is_none());
        }
    }
    let generation = marked
        .first()
        .and_then(|v| v.1)
        .map_or(u32::MAX, |e| e.generation);
    println!(
        "lifesteps,{rows},{},{stage},{},{},{},{generation}",
        seed as u32,
        since.0,
        s.revision().0,
        marked.len()
    );
}
pub fn observe() {
    for seed in [false, true] {
        let success = lifecycle_cases::answer(seed);
        for rows in [64, 512] {
            if seed && rows == 512 {
                continue;
            }
            let mut s = Store::new(rows, vec![]);
            if seed {
                s.work().inject(Fault::SkipEntityDeaths);
            }
            let start = s.revision();
            let a = s.spawn(());
            marks(&s, start, rows, seed, 0);
            let saved = s.capture();
            let before = s.revision();
            assert!(s.despawn(a));
            marks(&s, before, rows, seed, 1);
            assert_eq!(success, s.marked_entities(before).next().is_some());
            if !success {
                continue;
            }
            let dead = s.revision();
            let b = s.spawn(());
            assert_eq!(a.index, b.index);
            assert_ne!(a, b);
            marks(&s, before, rows, seed, 2);
            marks(&s, dead, rows, seed, 3);
            marks(&s, s.revision(), rows, seed, 4);
            let since = s.revision();
            s.restore(&saved);
            marks(&s, since, rows, seed, 5);
        }
    }
    bindings::observe();
    poison_cases::observe();
}
mod bindings {
    include!(env!("STORE_FALLBACK_CONTRACT"));
    include!("pages.rs");
    pub fn observe() {
        page_observations();
        for linked in [false, true] {
            for mask in 0..4 {
                let mut s = if linked { bound() } else { unbound() };
                let e = s.spawn(());
                if mask & 1 != 0 { s.insert(e, Src(8)); }
                if mask & 2 != 0 { s.insert(e, Dst(9)); }
                s.work().reset();
                let row = s.get::<Dst>(e);
                let holds = s.work().counters().holds_taken();
                let value = row.map_or(0, |r| r.0);
                assert_eq!(s.has::<Dst>(e), value != 0);
                println!("routing,{},{mask},{value},{holds}", linked as u32);
            }
        }
        // Require the successful call before suppressing expected panics.
        let s = bound();
        assert_eq!(s.fallback(s.slot::<Dst>()), Some(s.slot::<Src>()));
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        for op in 0..=10 {
            let mut s = unbound();
            if op == 4 || op == 6 || op == 7 {
                bind_numbers(&mut s);
            }
            // SAFETY: same transparent u32 layout.
            if op == 5 {
                unsafe { s.set_fallback::<Dst2, Dst>() };
            }
            if op == 9 || op == 7 {
                s.spawn(Src(1));
            }
            if op == 10 {
                s.spawn(Dst(1));
            }
            let _snapshot = (op == 8 || op == 7).then(|| s.capture());
            // As in the stock binding tests, the mismatched cases refuse
            // before publication. All installed edges have identical layout.
            let result = catch_unwind(AssertUnwindSafe(|| unsafe {
                match op {
                    1 => s.set_fallback::<Dst, Dst>(),
                    2 => s.set_fallback::<Bytes, Wide>(),
                    3 => s.set_fallback::<Src, Src2>(),
                    4 => s.set_fallback::<Dst, Dst2>(),
                    5 => s.set_fallback::<Src, Dst2>(),
                    6 => s.set_fallback::<Src2, Dst>(),
                    _ => bind_numbers(&mut s),
                }
            }));
            let code = match result {
                Ok(()) => {
                    assert_eq!(s.fallback(s.slot::<Dst>()), Some(s.slot::<Src>()));
                    0
                }
                Err(err) => {
                    let msg = said(err);
                    let reasons = [
                        "cannot fall back to itself",
                        "differ in layout",
                        "is not a derived column",
                        "fallback chains are not allowed",
                        "already falls back to another column",
                    ];
                    if let Some(i) = reasons.iter().position(|v| msg.contains(v)) {
                        i + 1
                    } else if msg.contains("capture") && msg.contains("Src") {
                        7
                    } else if msg.contains("rows") && msg.contains("Src") {
                        8
                    } else if msg.contains("rows") && msg.contains("Dst") {
                        10
                    } else {
                        panic!("{msg}")
                    }
                }
            };
            println!("binding,{op},{code}");
        }
        std::panic::set_hook(hook);
    }
}
