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
        println!("\tif sw_clean_bytes(s: s.as_slice())!={}: return false",p.cleaning_bytes());
        let (end, live) = p.totals();
        let victim = p.victim().map_or(0, |f| u64::from(f) + 1);
        println!("\tif s[0]!={end} or s[1]!={live} or s[2]!={victim}: return false");
        println!("\treturn sw_clean_due(s: s.as_slice(), seal: {}, stalled: {}, merging: {}, relocating: false, disabled: false)=={}",p.seal,p.stalled,p.merging.is_some(),p.cleaning_owed());
    }
}

pub(super) fn turns() {
    observed::turns();
    use super::{case, example, RunFile};
    for i in 0..54usize {
        let length = if i >= 48 { 3072 } else { 4096 };
        let mut native = example();
        let p = native.parts.as_mut().unwrap();
        let store = &mut native.store;
        let files = store.files.get_mut();
        let total = [0, 1, 2, 3, 3, 2][i % 6];
        p.seal = 1 << 20;
        for (number, end, live) in [(9, 65536, 61440), (10, 65536, 61440), (11, 4096, 0)] {
            p.files
                .insert(number, RunFile::stated(number, 123, end, live));
        }
        let mut original = vec![];
        for j in 0..total {
            let root_file = if (i + j) % 3 == 0 { 10 } else { 9 };
            p.streams[0].open = Some(root_file);
            let mut out = p.appends(0, 100);
            let mut parts = vec![];
            for a in 0..3 {
                let file = if (i / 6 + j) % 4 == 0 || (a + j + i) % 5 == 0 {
                    10
                } else {
                    9
                };
                let offset = 4096 + (a + if i % 2 == 0 { 0 } else { j * 3 }) as u64 * 4096;
                let key = vec![a as u8];
                parts.push(Part {
                    file,
                    offset,
                    length,
                    rows: 1,
                    first: key.clone(),
                    last: key,
                    ..Default::default()
                });
            }
            let io = PageIo {
                parts: p,
                files,
                out: Some(&mut out),
            };
            let root = Table::new(io).rewrite(None, &[], &parts).unwrap().unwrap();
            p.files.get_mut(&root_file).unwrap().end = root.offset + 4096;
            p.files.get_mut(&root_file).unwrap().referenced = root.offset;
            let run = p.run_of(files, root, parts.clone()).unwrap();
            original.push((root, parts));
            p.list.push(run);
        }
        p.streams[0].open = (i % 2 == 0).then_some(9);
        p.streams[2].open = Some(11);
        p.files.get_mut(&9).unwrap().referenced = 0;
        p.seal = [
            16, 21856, 32768, 65536, 131072, 262144, 65536, 1048576, 32768,
        ][i / 6];
        let saved = match i % 4 {
            0 => None,
            1 => Some((9, 0)),
            2 => Some((9, 70000)),
            _ => Some((77, 1)),
        };
        p.cleaning = saved;
        let opened = p.streams[0].open;
        let stop = p.stop();
        let (used, live) = p.totals();
        assert_eq!(p.victim(), Some(9));
        p.clean(store).unwrap();
        let (after, kept) = p.totals();
        case("cleanturn", i);
        println!(
            "\tvar c: FixedArray[u64,9]=fixed_new()\n\tvar runs: FixedArray[u64,42]=fixed_new()"
        );
        println!("\tif not sw_clean_start(edit c: c.as_mut_slice(), victim: 9, previous: {}, waste: {}, used: {used}, live: {live}, stop: {stop}, runs: {total}): return false",saved.map_or(0,|t|t.0+1),saved.map_or(0,|t|t.1));
        println!(
            "\tif sw_clean_seal(c: c.as_slice(), opened: {})!={}: return false",
            opened.map_or(0, |f| f + 1),
            opened != p.streams[0].open
        );
        if let Some((_, waste)) = p.cleaning {
            println!("\tif c[5]!={waste}: return false");
        }
        for (j, ((root, parts), run)) in original.iter().zip(p.list.iter()).enumerate() {
            let start = j * 14;
            let output = |at: usize, n: u64| println!("\truns[{}]={n}", start + at);
            output(0, root.file.into());
            output(
                1,
                if *root == run.root {
                    0
                } else {
                    assert_eq!(run.root.file, 11);
                    run.root.offset
                },
            );
            for (a, (part, new)) in parts
                .iter()
                .zip(run.held.borrow().as_ref().unwrap().iter())
                .enumerate()
            {
                output(2 + a * 4, part.file.into());
                output(3 + a * 4, part.offset);
                output(4 + a * 4, new.file.into());
                output(5 + a * 4, new.offset);
            }
        }
        println!("\tif not sw_test_clean_turn(edit c: c.as_mut_slice(), runs: runs.as_slice().take({}), length: {length}): return false",total*14);
        println!("\treturn sw_clean_finish(c: c.as_slice(), present: {}, used: {after}, live: {kept})=={}",p.files.contains_key(&9),if p.cleaning.is_some(){0}else if p.stalled{2}else{1});
    }
}

mod observed {
    include!(env!("SW_CLEAN_METER"));
    pub(super) fn turns() {
        let meter = Meter {
            counts: Default::default(),
        };
        super::super::case("listmeter", 0);
        println!("\tvar m: FixedArray[u64,4]=fixed_new()");
        for (bytes, files) in [(0, 0), (4096, 1), (8192, 0), (0, 0), (4096, 3)] {
            meter.count_list(bytes, files);
            let [total, peak, changes, count] = meter.counts.get().list;
            println!("\tif not sw_list_work(edit counts: m.as_mut_slice(), bytes: {bytes}, files: {files}): return false");
            println!("\tif m[0]!={total} or m[1]!={peak} or m[2]!={changes} or m[3]!={count}: return false");
        }
        println!("\treturn true");
        super::super::case("cleanstep", 0);
        println!(
            "\tvar c: FixedArray[u64,5]=fixed_new()\n\tvar held: FixedArray[u64,2]=fixed_new()"
        );
        for (rows, bytes, written, emptied) in [
            (0, 0, 0, 0),
            (7, 90, 8192, 0),
            (3, 124, 4096, 1),
            (27, 96, 0, 0),
            (9, 9, 20480, 1),
        ] {
            meter.note_copy(rows, bytes);
            meter.count_cleaning(written, emptied);
            let m = meter.counts.get();
            println!("\tif not sw_clean_peak(edit held: held.as_mut_slice(), rows: {rows}, bytes: {bytes}): return false");
            println!("\tif not sw_clean_progress(edit counts: c.as_mut_slice(), written: {written}, emptied: {emptied}): return false");
            println!(
                "\tif held[0]!={} or held[1]!={}: return false",
                m.held[0], m.held[1]
            );
            println!(
                "\tif c[0]!={} or c[1]!={} or c[2]!={} or c[3]!={} or c[4]!={}: return false",
                m.cleaned, m.cleanings, m.emptied, m.slices, m.largest
            );
        }
        println!("\treturn true");
    }
}

pub(super) fn page_cases() {
    use super::{case,example,RunFile};
    use crate::space::literal;
    for (i,total) in [1,2,20,50,110,170,257,400].into_iter().enumerate() {
        let mut native=example();
        let p=native.parts.as_mut().unwrap();
        let files=native.store.files.get_mut();
        p.seal=8192;
        for n in 9..12 { p.files.insert(n,RunFile::stated(n,100,4096,0)); }
        p.streams[0]=super::spare::clean_stream();
        let mut out=p.appends(0,100);
        let mut parts=vec![];
        for j in 0..total {
            let mut key=(j as u32).to_be_bytes().to_vec();
            key.resize(170,5);
            parts.push(Part{file:15,offset:4096+j as u64*4096,length:4096,rows:1,
                first:key.clone(),last:key,..Default::default()});
        }
        let io=PageIo{parts:p,files,out:Some(&mut out)};
        let root=Table::new(io).rewrite(None,&[],&parts).unwrap().unwrap();
        let refs=Table::new(PageIo{parts:p,files,out:None}).pages(root).unwrap();
        let names=literal(&refs.iter().map(|r|r.file as u8).collect::<Vec<_>>());
        for (j,target) in [9,10,11,15,12].into_iter().enumerate() {
            p.cleaning=(j!=4).then_some((target,77));
            let hit=p.reaches(files,root,target).unwrap();
            case("cleanpage",i*5+j);
            println!("\treturn sw_test_clean_pages(names: {names}, target: {target}, active: {}, moving: {}, seen: {hit}, pages: {})",j!=4,p.emptying().map_or(0,|v|v+1),p.moves_pages());
        }
    }
}
