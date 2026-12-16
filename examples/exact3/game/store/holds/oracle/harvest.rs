#![allow(dead_code, unused_imports, unused_macros)]
include!(env!("STORE_FALLBACK"));

// Same fixture as tests/fallback.rs. Include the two page seams and the
// final short page, then sample the interior with a reproducible stream.
pub fn presence() {
    let mut seed = 0xb0871u32;
    for rows in [64, 512] {
        let mut s = store(rows);
        let n = (rows * 2 + 19) as u32;
        let mut es = Vec::new();
        for i in 0..n {
            let e = s.spawn(Tag(i));
            if !i.is_multiple_of(11) {
                s.insert(e, Source(1000 + i));
                if i >= rows as u32 && i.is_multiple_of(3) {
                    s.insert(e, DerivedVal(2000 + i));
                }
            }
            es.push(e);
        }
        let w = rows as u32;
        for i in [0,1,11,62,63,64,65,w-1,w,w+1,2*w-1,2*w,n-1].into_iter()
            .chain((0..48).map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                seed % n
            }))
        {
            let e = es[i as usize];
            for (slot, expected) in [(s.slot::<Source>(),s.own_has::<Source>(e)),
                                    (s.slot::<DerivedVal>(),s.own_has::<DerivedVal>(e))] {
                let col = &s.columns()[slot];
                print!("presence,{rows},{i},{}", u32::from(expected));
                for j in 0..8 {
                    let word = if j < rows / 64 { col.page_word(i as usize / rows,j) } else { 0 };
                    print!(",{},{}",word as u32, word >> 32);
                }
                println!();
            }
        }
    }
}
