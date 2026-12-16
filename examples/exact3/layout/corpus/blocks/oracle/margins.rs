
    let mut data = [0i32; 321];
    let mut cases = Vec::new();
    loop {
        let used = crate::lc::lc_blocks_margin_case(scroll, cases.len() as u32, &mut data).unwrap();
        if used == 0 {
            break;
        }
        let row = &data[..usize::try_from(used).unwrap()];
        let start = 1 + usize::try_from(row[0]).unwrap();
        let name = String::from_utf8(row[1..start].iter().map(|&x| u8::try_from(x).unwrap()).collect()).unwrap();
        let mut at = 0;
        let root = crate::lc_generator::read(&row[start..], &mut at);
        assert_eq!(start + at, row.len());
        cases.push((name, root));
    }
    cases
