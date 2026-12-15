pub(super) fn cases() {
    use super::{case, example, slice, RunFile};
    let mut random = 772u64;
    let mut next = || {
        random = random.wrapping_mul(6364136223846793005).wrapping_add(1);
        random >> 32
    };
    for i in 0..80 {
        let mut store = example();
        let p = store.parts.as_mut().unwrap();
        p.seal = [100, 400, 800, 1024, 32768, 1 << 20][i % 6];
        p.stalled = i % 19 == 10;
        if i % 23 == 15 {
            p.merging = Some(slice::held(false, 0, 1));
        }
        let mut rows = vec![];
        if i == 79 {
            p.seal = 100;
            rows.push((1000, 750, false, 0));
        } else if i < 9 {
            for j in 0..2 {
                let (used, live) = match i {
                    0 => (100, 75),
                    1 => (100, 76),
                    2 => (101, 76),
                    3 => (100 + j * 100, 50 + j * 50),
                    4 => (200 - j * 100, 100 - j * 50),
                    5 => (400, 300),
                    6 => (200, 100),
                    7 => (1_000_000_000_000_000_000 - j, 500_000_000_000_000_000 - j),
                    _ => (100, 0),
                };
                rows.push((used, live, false, 0));
            }
        } else {
            for _ in 0..(i % 8) {
                let used = next() % 20000;
                rows.push((used, next() % (used + 1), next() % 5 == 0, next() % 30000));
            }
        }
        case("reclaimclean", i);
        println!("\tvar s: FixedArray[u64,7]=fixed_new()");
        for (j, (used, live, values, physical)) in rows.into_iter().enumerate() {
            let number = 8 + j as u32;
            let file = RunFile {
                number,
                values,
                end: used + 4096,
                referenced: live,
                ..Default::default()
            };
            p.files.insert(number, file);
            p.lengths.borrow_mut().insert(number, physical);
            if j < 2 && (i % 4 == j || i == 8) {
                p.streams[j].open = Some(number);
            }
            if i >= 9 && i % 5 == 1 && j == 1 {
                p.cleaning = Some((number, 0));
            }
            println!(
                "\tif sw_clean_used(end: {}, physical: {physical})!={}: return false",
                file.end,
                p.used(&file)
            );
            println!("\tif not sw_clean_visit(edit s: s.as_mut_slice(), file: {number}, used: {}, live: {live}, values: {values}, active: {}, opened: {}, dense: false): return false",p.used(&file),p.cleaning.is_some_and(|c|c.0==number),p.in_use(number));
        }
        let (end, live) = p.totals();
        let victim = p.victim().map_or(0, |f| u64::from(f) + 1);
        println!("\tif s[0]!={end} or s[1]!={live} or s[2]!={victim}: return false");
        println!("\treturn sw_clean_due(s: s.as_slice(), seal: {}, stalled: {}, merging: {}, relocating: false, disabled: false)=={}",p.seal,p.stalled,p.merging.is_some(),p.cleaning_owed());
    }
}
