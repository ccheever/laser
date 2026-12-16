#![allow(dead_code, unused_imports, unused_macros)]
include!(env!("STORE_FALLBACK_CONTRACT"));

fn emit(s: &Store, op: u32, e: Entity, value: u32) {
    let own = s.own_has::<Dst>(e);
    let read = s.get::<Dst>(e).map(|x| x.0);
    let src = s.get::<Src>(e).map(|x| x.0);
    println!("{op},{},{value},{},{},{},{},{}", e.index, own as u32,
        src.is_some() as u32, src.unwrap_or(0), read.is_some() as u32, read.unwrap_or(0));
}

fn main() {
    // The pinned mixed backing and pure backing inputs.
    let mut s = bound();
    let a = s.spawn(Src(1));
    emit(&s, 0, a, 1);
    s.insert(a, Dst(100));
    emit(&s, 1, a, 100);
    let b = s.spawn(Src(2));
    emit(&s, 0, b, 2);
    let p = s.pages::<Dst>();
    let page = p.page(0).unwrap();
    assert_eq!(page.word(0), 3);
    page.for_each_run(0..ROWS, |start, values| {
        for (j, v) in values.iter().enumerate() {
            emit(&s, 5, s.at((start+j) as u32).unwrap(), v.0);
        }
    });
    drop(p);
    assert_eq!(s.remove::<Dst>(a).unwrap().0, 100);
    emit(&s, 3, a, 0);
    s.insert(a, Src(8));
    emit(&s, 0, a, 8);
    // A destination or source may disappear entirely on restore.
    let before = s.capture();
    emit(&s, 4, a, 0);
    for _ in 2..129 { s.spawn(()); }
    let late = s.at(128).unwrap();
    s.insert(late, Dst(19));
    emit(&s, 1, late, 19);
    s.restore(&before);
    emit(&s, 7, late, 0);
    drop(before);
    emit(&s, 8, late, 0);

    // The source and its derived overrides survive a capture, a sequence
    // of writes, removals and release of the originating capture.
    let mut s = bound();
    let mut all = Vec::new();
    for i in 0..2*ROWS as u32+7 {
        let e = s.spawn(Src(i));
        emit(&s, if i == 0 { 9 } else { 0 }, e, i);
        if i % 5 == 3 && i >= ROWS as u32 {
            s.insert(e, Dst(1000+i));
            emit(&s, 1, e, 1000+i);
        }
        all.push(e);
    }
    let capture = s.capture();
    emit(&s, 4, all[0], 0);
    let opened = Store::open(&capture);
    s.query::<&mut Src>().for_each_run(|_, rows| rows.iter_mut().for_each(|r| r.0+=10_000));
    for e in &all { emit(&s, 0, *e, e.index+10_000); }
    s.query::<&mut Dst>().for_each(|mut r| r.0+=20_000);
    for e in &all {
        if s.own_has::<Dst>(*e) { emit(&s, 1, *e, 21_000+e.index); }
    }
    for e in all.iter().step_by(7) {
        s.remove::<Src>(*e);
        emit(&s, 2, *e, 0);
    }
    drop(capture);
    for e in &all { emit(&opened, 6, *e, 0); }
    for e in &all { emit(&s, 5, *e, s.get::<Dst>(*e).map_or(0, |x| x.0)); }
    drop(opened);
    emit(&s, 8, all[0], 0);

    // Repeated detachment and restore under a bounded two-block budget.
    let mut seed = 0x8234_712fu32;
    for round in 0..4 {
        let capture = s.capture();
        emit(&s, 4, all[0], 0);
        for _ in 0..32 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let e = all[seed as usize % all.len()];
            if seed&1 == 0 {
                s.insert(e, Src(seed));
                emit(&s, 0, e, seed);
            } else {
                s.insert(e, Dst(seed));
                emit(&s, 1, e, seed);
            }
        }
        if round%2 == 0 {
            s.restore(&capture);
            emit(&s, 7, all[0], 0);
        }
        drop(capture);
        emit(&s, 8, all[0], 0);
        for e in &all { emit(&s, 5, *e, s.get::<Dst>(*e).map_or(0, |x| x.0)); }
    }
}
