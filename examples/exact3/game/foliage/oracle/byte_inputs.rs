// Differential of the two byte-taking K entries. WGSL is opaque here.
// A fragment is a UTF-8 string. The only added bytes are three newlines.
use exact_game_foliage::k;
use exact_game_terrain::ROAD_PROFILE_WGSL;
const FIELD: &[u8] = include_bytes!("../src/foliage.wgsl");

fn next(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}

fn fragment(seed: &mut u32, i: usize, buf: &mut Vec<u8>) {
    const PARTS: &[&[u8]] = &[
        b"",
        b"\r\n",
        b"\0",
        b"//\n",
        b"{\n{",
        b"}}",
        b"\x7f",
        "é".as_bytes(),
        "日".as_bytes(),
        "🌾".as_bytes(),
        b"\xf4\x8f\xbf\xbf",
        b"\xc0\x80",
        b"\xed\xa0\x80",
        b"\xf4\x90\x80\x80",
        b"\xe0\xa0",
        b"\xff",
    ];
    buf.clear();
    if i < 256 {
        buf.push(i as u8);
        return;
    }
    if i % 4096 == 0 {
        buf.resize(4096, b'x');
        return;
    }
    for _ in 0..(next(seed) >> 29) {
        let choice = next(seed);
        if choice % 7 == 0 {
            buf.push((choice >> 9) as u8);
        } else {
            buf.extend_from_slice(PARTS[(choice >> 28) as usize]);
        }
    }
}

fn main() {
    let mut seed = 0x613b29e7;
    let mut inputs: [Vec<u8>; 4] = std::array::from_fn(|_| Vec::new());
    let mut want = Vec::new();
    let mut dst = Vec::new();
    let mut total = [0usize; 2];
    let mut accepted = [0usize; 2];
    for i in 0..1_000_000 {
        for (index, buf) in inputs.iter_mut().enumerate() {
            fragment(&mut seed, i + index * 256, buf);
        }
        for variant in 0..2 {
            let [a, b, c, d] = inputs.each_ref().map(Vec::as_slice);
            let parts = if variant == 0 {
                [a, b, c, d]
            } else {
                [a, ROAD_PROFILE_WGSL.as_bytes(), c, FIELD]
            };
            let needed = parts.iter().map(|p| p.len()).sum::<usize>() + 3;
            let cap = match next(&mut seed) >> 30 {
                0 => needed - 1,
                1 => needed + 1,
                _ => needed,
            };
            dst.resize(cap + 1, 0xa5);
            dst.fill(0xa5);
            let valid = cap >= needed && parts.iter().all(|p| std::str::from_utf8(p).is_ok());
            let result = if variant == 0 {
                k::fl_shader(a, b, c, d, &mut dst[..cap])
            } else {
                k::fl_source(a, c, &mut dst[..cap])
            };
            let correct = if valid {
                want.clear();
                for (j, p) in parts.iter().enumerate() {
                    if j > 0 {
                        want.push(b'\n');
                    }
                    want.extend_from_slice(p);
                }
                dst[..needed] == want && dst[needed..].iter().all(|&v| v == 0xa5)
            } else {
                dst.iter().all(|&v| v == 0xa5)
            };
            if !matches!(result,Ok(ok) if ok==valid) || !correct {
                panic!("first mismatch at {i}, variant {variant}, cap {cap}, inputs {inputs:?}, wanted {valid}, got {result:?}");
            }
            total[variant] += 1;
            accepted[variant] += usize::from(valid);
        }
    }
    for j in 0..2 {
        assert!(accepted[j] > 0 && accepted[j] < total[j]);
    }
    println!("{} {} {} {}", total[0], accepted[0], total[1], accepted[1]);
}
