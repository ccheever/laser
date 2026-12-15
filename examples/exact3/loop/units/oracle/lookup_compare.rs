fn lo_lookup_compare() -> usize {
    let mut state = 0x18a39e846afdu64;
    let mut draw = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        state ^ (state >> 33)
    };
    let mut tested = 0;
    for _ in 0..10_000 {
        let n = draw() % 16;
        let mut catalog = budget::lo_empty();
        let mut unit = Unit::default();
        for i in 0..n {
            let dir = format!("{}/{}", draw() % 4, draw() % 8);
            catalog
                .owner_by_directory
                .insert(dir.clone(), format!("p{i}"));
            unit.paths.push(dir);
        }
        if draw() % 3 == 0 {
            catalog
                .owner_by_directory
                .insert(String::new(), "root".into());
        }
        if draw() % 3 == 0 {
            unit.paths.push("loop/tables/units".into());
        }
        for _ in 0..100 {
            let path = match draw() % 6 {
                0 => String::new(),
                1 => "a/b/é".to_owned(),
                2 => format!("/{}/", draw() % 4),
                3 => format!("{}/{}/file", draw() % 4, draw() % 8),
                _ => format!("{}/{}", draw() % 4, draw() % 8),
            };
            unit.whole_tables = draw() % 7 == 0;
            unit.source = (draw() % 5 == 0).then(|| path.clone());
            assert_eq!(catalog.owner(&path), lo_owner(&catalog, &path).0);
            assert_eq!(unit.reads_unit_file(&path), lo_reads_file(&unit, &path));
            tested += 1;
        }
    }
    tested
}
