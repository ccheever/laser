fn cases() -> String {
    use std::fmt::Write;
    let mut rows = String::new();
    let mut seed = 1190u32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    for size in 0..32 {
        let n = size % 13;
        let mut values = (0..n).map(Some).collect::<Vec<_>>();
        for i in 0..n {
            values.swap(i, draw() as usize % n);
        }
        values.resize(size, None);
        if size > 1 { values.rotate_left(1); }
        let weights = (0..size).map(|_| if draw() % 4 == 1 {size as u64+1} else {1}).collect::<Vec<_>>();
        let keep = heaviest_increasing(&values, |i| weights[i], n);
        let places = values.iter().map(|v| v.map_or(0, |p| p+1)).collect::<Vec<_>>();
        let bits = keep.iter().map(|b| u8::from(*b)).collect::<Vec<_>>();
        writeln!(rows, "[{n},{places:?},{weights:?},{bits:?}]").unwrap();
    }
    rows
}
