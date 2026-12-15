fn publications() {
    use super::{case, example, Fixture, RunFile};
    for (i, (live, used)) in [
        (0, 0),
        (0, 1),
        (1, 1),
        (1, 2),
        (2, 3),
        (3, 4),
        (2, 4),
        (7, 10),
        (10, 15),
        (9, 15),
    ]
    .into_iter()
    .enumerate()
    {
        let mut native = example();
        let p = native.parts.as_mut().unwrap();
        p.files
            .insert(8, RunFile::stated(8, 777, 4096 + used, live));
        p.streams[0].open = Some(8);
        let mut out = p.appends(0, 42);
        case("publishpaths", i);
        println!(
            "\tif sw_publish_append(live: {live}, used: {used}, fresh: false)!={}: return false",
            out.file == 8
        );
        let previous = p.streams[0].open.map_or(0, |f| u64::from(f) + 1);
        let before = if i % 3 == 0 { 131072 } else { 4096 };
        p.lengths.get_mut().insert(8, before);
        out.touched = vec![(8, 8192)];
        if i % 2 == 0 {
            out.file = 9;
        }
        p.adopt(&out, 0);
        println!(
            "\tif sw_publish_open(current: {previous}, file: {})!={}: return false",
            out.file,
            p.streams[0].open.map_or(0, |f| u64::from(f) + 1)
        );
        println!(
            "\treturn sw_publish_end(physical: {before}, committed: 8192)=={}",
            p.lengths.borrow()[&8]
        );
    }
    for i in 0..24 {
        let mut native = example();
        let p = native.parts.as_mut().unwrap();
        p.commit = 42;
        p.frozen_last = (i % 2 == 0).then_some(97);
        let job = Job {
            frozen: i % 4 < 2,
            from: 0,
            to: 0,
        };
        for id in 8..13 {
            p.files.insert(
                id,
                RunFile {
                    number: id,
                    id: id as u64,
                    end: 4096,
                    values: id >= 11,
                    referenced: if id == 11 { 77 } else { 0 },
                },
            );
        }
        let mut out = p.appends(0, 42);
        if i % 3 != 0 {
            out.touched.push((8, 12288));
            out.file = 8;
        }
        if i % 3 == 2 {
            out.touched.push((9, 16384));
            out.file = 9;
        }
        if i >= 6 {
            let mut apart = p.appends(3, 42);
            apart.touched.push((11, 65536));
            apart.file = 11;
            if i >= 12 {
                apart.touched.push((12, 8192));
                apart.file = 12;
            }
            out.apart = Some(Box::new(apart));
        }
        p.publish(&mut native.store, &mut out, 0, job).unwrap();
        let answer = p.prepared.as_ref().unwrap();
        let values = out.apart.as_ref().map_or(&[][..], |a| &a.touched);
        let n = values.len() + out.touched.len();
        case("publishturn", i);
        println!("\tvar v: FixedArray[u32,2]=fixed_new()\n\tvar t: FixedArray[u32,2]=fixed_new()\n\tvar order: FixedArray[u32,4]=fixed_new()\n\tvar open: FixedArray[u64,4]=fixed_new()");
        for (vec, k) in [(values, "v"), (&out.touched[..], "t")] {
            for (j, (f, _)) in vec.iter().enumerate() {
                println!("\t{k}[{j}]={f}");
            }
        }
        for (j, s) in p.streams.iter().enumerate() {
            println!("\topen[{j}]={}", s.open.map_or(u64::MAX, u64::from));
        }
        println!("\tif sw_publish_sync(values: v.as_slice().take({}), parts: t.as_slice().take({}), early: false, late: false, edit order: order.as_mut_slice().take_mut({n}))!={}: return false",values.len(),out.touched.len(),answer.synced.len());
        for (j, file) in answer.synced.iter().chain(&answer.late).enumerate() {
            println!("\tif order[{j}]!={file}: return false");
        }
        for id in 8..13 {
            println!("\tif sw_publish_keep(live: {}, open: open.as_slice(), number: {id})!={}: return false",if id==11{77}else{0},!answer.dead.contains(&id));
        }
        println!(
            "\treturn sw_publish_commit(frozen: {}, known: {}, last: 42, pending: 97)=={}",
            job.frozen,
            i % 2 == 0,
            answer.layout.commit
        );
    }
    for i in 0..16 {
        let mut native = example();
        let p = native.parts.as_mut().unwrap();
        let mut files = Fixture::new();
        let mut reached = vec![];
        for id in 8..13 {
            p.files.insert(
                id,
                RunFile {
                    number: id,
                    id: id as u64,
                    end: 4096,
                    values: id == 11,
                    referenced: 123,
                },
            );
        }
        p.streams[0].open = Some(12);
        let mut out = p.appends(0, 42);
        let mut parts = vec![];
        for j in 0..5 {
            let file = if j == i % 6 {
                [8, 11, 7, 13][i / 4]
            } else {
                8 + (j % 3) as u32
            };
            let length = 9 + j as u32;
            let key = vec![j as u8];
            parts.push(Part {
                file,
                offset: 4096 * (1 + j as u64),
                first: key.clone(),
                last: key,
                rows: 1,
                length,
                ..Default::default()
            });
            reached.extend([file, length]);
        }
        let io = PageIo {
            parts: p,
            files: &mut files,
            out: Some(&mut out),
        };
        let root = Table::new(io).rewrite(None, &[], &parts).unwrap().unwrap();
        reached.extend([root.file, PAGE as u32]);
        let run = p.run_of(&mut files, root, parts).unwrap();
        p.list.push(run);
        let result = p.reference(&mut files);
        case("publishcharge", i);
        println!("\tvar ledger: FixedArray[u64,15]=fixed_new()\n\tvar reached: FixedArray[u64,12]=fixed_new()");
        for (j, f) in p.files.values().enumerate() {
            println!("\tledger[{}]={}\n\tledger[{}]={}\n\tledger[{}]=sw_publish_clear(value: {}, referenced: 123)",j*3,f.number,j*3+1,f.values as u32,j*3+2,f.values);
        }
        for (j, v) in reached.into_iter().enumerate() {
            println!("\treached[{j}]={v}");
        }
        println!(
            "\tif not sw_publish_page(parts_only: false, emptying: 13, file: {}): return false",
            root.file
        );
        println!("\tif sw_publish_reached(edit files: ledger.as_mut_slice(), reached: reached.as_slice())!={}: return false",result.is_ok());
        for (j, f) in p.files.values().enumerate() {
            println!("\tif ledger[{}]!={}: return false", j * 3 + 2, f.referenced);
        }
        println!("\treturn true");
    }
}
