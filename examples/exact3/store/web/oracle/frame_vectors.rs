fn frame_vectors() {
    let list = parts(123);
    let mut table = Table::new(Memory::default());
    let root = table.rewrite(None, &[], &list).unwrap().unwrap();
    let trace = |reads: &[u64]| {
        reads
            .iter()
            .map(|n| (n / PAGE as u64 - 1) as u8)
            .collect::<Vec<_>>()
    };
    for (j, asks) in [
        vec![],
        vec![0],
        vec![1],
        vec![41],
        vec![42],
        vec![43, 81],
        vec![82, 83],
        vec![0, 1, 1, 41, 42, 42, 42, 82, 83, 123, 124],
        vec![124],
        vec![
            0, 0, 2, 4, 7, 9, 13, 31, 53, 54, 55, 59, 80, 87, 119, 122, 123, 124,
        ],
    ]
    .into_iter()
    .enumerate()
    {
        table.pages.reads.clear();
        let data = asks
            .iter()
            .map(|&i| {
                if i == 0 {
                    key(0, 0)
                } else {
                    key(1, (i as u64 - 1) * 10)
                }
            })
            .collect::<Vec<_>>();
        let mut keys = data
            .iter()
            .enumerate()
            .map(|(i, k)| (k.as_slice(), i))
            .collect::<Vec<_>>();
        let mut visits = Vec::new();
        table
            .groups(root, &mut keys, &mut |_, p, g| {
                visits.extend([
                    (p.offset >> 18) as u8,
                    g[0].1 as u8,
                    (g[0].1 + g.len()) as u8,
                ]);
                Ok(())
            })
            .unwrap();
        codecs::case("treeroute", j);
        println!(
            "\treturn sw_test_table_route(keys: {}, reads: {}, visits: {})",
            literal(&asks),
            literal(&trace(&table.pages.reads)),
            literal(&visits)
        );
    }
    let mut i = 0;
    for (drop, add) in [
        (vec![], vec![]),
        (vec![1], vec![]),
        (vec![41, 42, 83], vec![41, 42, 83]),
        (vec![42, 50, 82], vec![42]),
        (vec![83], vec![83]),
        (vec![123], vec![123]),
        (vec![2, 6, 40, 47, 50, 81, 104], vec![6, 47, 104]),
    ] {
        for (moving, whole) in [(false, false), (true, false), (false, true)] {
            let mut t = Table::new(Memory::default());
            let root = t.rewrite(None, &[], &list).unwrap();
            let remove = drop
                .iter()
                .map(|&j| list[j as usize - 1].first.clone())
                .collect::<Vec<_>>();
            let insert = add
                .iter()
                .map(|&j| list[j as usize - 1].clone())
                .collect::<Vec<_>>();
            if moving {
                t.moving = Some(7);
            }
            if whole {
                t.seed = Seed::WholeTable;
            }
            t.rewrite(root, &remove, &insert).unwrap();
            codecs::case("treewrite", i);
            i += 1;
            println!("\treturn sw_test_table_rewrite(removed: {}, added: {}, moving: {moving}, whole: {whole}, reads: {})",literal(&drop),literal(&add),literal(&trace(&t.pages.reads)));
        }
    }
}
