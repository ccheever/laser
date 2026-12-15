
    let mut cases = Vec::new();
    for i in 0.. {
        let mut data = [0i32; 160];
        let n = crate::lc::lc_flex_gutter(i, &mut data).unwrap();
        if n == 0 { break; }
        let row = &data[..usize::try_from(n).unwrap()];
        let mut at = 1 + row[0] as usize;
        let name = String::from_utf8(row[1..at].iter().map(|&c| u8::try_from(c).unwrap()).collect()).unwrap();
        let root = crate::lc_generator::read(row, &mut at);
        assert_eq!(at, row.len());
        cases.push((name,root));
    }
    cases
