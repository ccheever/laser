use exact_core_layout::templates::*;
use exact_layout::{GridTrackSize, LengthValue};
use std::hint::black_box;

fn emit(op: u32, src: &[u32], dst: &[u32]) {
    print!("{op} {} {}", src.len(), dst.len());
    for x in src.iter().chain(dst) {
        print!(" {x}");
    }
    println!();
}

fn item(t: &GridTrackSize) -> [u32; 3] {
    use GridTrackSize::*;
    match t {
        Auto => [0, 0, 0],
        MinContent => [1, 0, 0],
        MaxContent => [2, 0, 0],
        Fr(v) => [4, 0, v.to_bits()],
        Length(l) | FitContent(l) => {
            let tag = if matches!(t, Length(_)) { 3 } else { 6 };
            match l {
                LengthValue::Px(v) => [tag, 1, v.to_bits()],
                LengthValue::AuthoredPercent(p) => {
                    let bp = (p.fraction() * 10000.).round() as i32;
                    assert_eq!(*p, exact_layout::AuthoredPercentage::from_basis_points(bp));
                    [tag, 3, bp as u32]
                }
                _ => unreachable!(),
            }
        }
        _ => unreachable!(),
    }
}
fn tracks(input: &[Track], rem: f32) {
    let (fixed, repeat) = reference(input, rem);
    let mut src = vec![rem.to_bits()];
    src.extend(encode(input));
    emit(1, &src, &track_words(fixed, repeat));
}
fn track_words(fixed: Vec<GridTrackSize>, repeat: Option<GridAutoRepeat>) -> Vec<u32> {
    let mut dst = vec![fixed.len() as u32, 0, 0];
    if let Some(r) = &repeat {
        dst[1] = r.at as u32;
        dst[2] = 2 + u32::from(r.fit);
    }
    for t in fixed.iter().chain(repeat.iter().flat_map(|r| &r.tracks)) {
        if let GridTrackSize::MinMax(pair) = t {
            dst.push(1);
            dst.extend(item(&pair.0));
            dst.extend(item(&pair.1));
        } else {
            dst.push(0);
            dst.extend(item(t));
            dst.extend([0; 3]);
        }
    }
    dst
}

fn bench(input: &[Track]) {
    let rust = || reference(black_box(input), black_box(16.));
    let laser = || k_tracks(black_box(input), black_box(16.));
    assert_eq!(rust(), laser());
    let run = |k| {
        let start = std::time::Instant::now();
        for _ in 0..100000 {
            black_box(if k { laser() } else { rust() });
        }
        start.elapsed().as_nanos()
    };
    run(true);
    run(false);
    println!("round,rust_ns,k_ns,control_rust_ns");
    for i in 0..17 {
        let a = run(i % 2 == 1);
        let b = run(i % 2 == 0);
        let (r, k) = if i % 2 == 0 { (a, b) } else { (b, a) };
        println!("{i},{r},{k},{}", run(false));
    }
}

fn main() {
    if std::env::args().nth(1).as_deref()==Some("generated") {return generated::run()}
    use Breadth::*;
    use Track::*;
    let columns = include!("columns.in");
    if std::env::args().nth(1).as_deref() == Some("bench") {
        return bench(&columns);
    }
    let loans=exact_core_layout::loan_sample();
    eprintln!("loans {loans:?}");
    tracks(&columns, 16.);
    tables();
    geometry();
    assert_eq!(exact_core_layout::line_history(),[0,u32::MAX,0,0,14]);
    let mut size = exact_core_layout::size_driver();
    assert_eq!(size(1,3,1,12,true,1,2),(4,4294967298,4294967297));
    assert_eq!(size(3,3,1,12,false,0,0),(0,4294967298,1));
    assert_eq!(size(2,3,1,12,false,0,0),(6,0,4294967296));
    assert_eq!(size(4,3,1,12,false,0,0),(0,4294967298,1));
    assert_eq!(exact_core_layout::section_order(&[19,20,273,16,18]),[6,0,1,4,1,1,5,1,1,3,2,1,7,3,0,2,3,0]);
    fonts();
    text_cases();
    turns();
    column_cases();
    select_options();
    reservations();
    payloads();
    polls();
    tracks(&[], 0.);
    let mut seed = 738211u32;
    for i in 0..32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = (seed as i32) as f32 / 65536.;
        let a = [
            Auto,
            MinContent,
            MaxContent,
            Px(x),
            Rem(x),
            Percent(seed as i32),
            Fr(x),
            FitPx(-x),
            FitRem(x),
            FitPercent(i32::MIN),
        ];
        let lo = a[i % 10];
        let hi = a[(i + 3) % 10];
        let mut v = vec![
            Size(lo),
            AutoFit(hi, None),
            MinMax(lo, hi),
            AutoFill(lo, Some(hi)),
            Size(hi),
        ];
        v.rotate_left(i % 5);
        tracks(&v, [0., 1., 12.5, 16.][i % 4]);
    }
}

fn tables() {
    use exact_core_layout::{group, placement};
    let fixture: &[u32] = &include!("sparse.in");
    for s in [
        fixture,
        &[0],
        &[1, 0, u32::MAX, 0, 0, 10, 0, 0, 2, 1],
        &[3,0,1,2,1,1,1,2,1,1],
        &[4,1,2,4,2,1,1,3,1,1],
        &[3, 0, 1, 3, 1, 1, 1, 2, 1, 0],
    ] {
        emit(2, s, &group(s));
    }
    let mut tall = vec![201];
    for _ in 0..200 {
        tall.extend([0, 1000, 0]);
    }
    emit(2, &tall, &group(&tall));
    let mut seed = 781221u32;
    for rows in 1..13 {
        let mut src = vec![rows];
        for r in 0..rows {
            for _ in 0..(seed % 6) {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                src.extend([r, 1 + seed % 7, (seed >> 8) % 5]);
            }
            seed = seed.rotate_left(7) + 1;
        }
        emit(2, &src, &group(&src));
    }
    for a in [
        [0, 0, 0, 0, 0],
        [0, 1, 0, 0, 3],
        [1, 2, 3, 4, 5],
        [7, 1, 4094, 3, 7],
        [2147483646, 0, 4095, 1, 1],
        [2147483647, 1, 5000, 10, 10],
        [u32::MAX, 4, u32::MAX, u32::MAX, 0],
    ] {
        emit(3, &a, &placement(&a));
    }
}

fn column_cases() {
    use std::collections::BTreeMap;
    let mut rows = BTreeMap::new();
    for (id, tracks) in [
        (17, vec![Track::Size(Breadth::Rem(1.25)), Track::AutoFit(Breadth::Auto, None)]),
        (u32::MAX, Vec::new()),
        (0, include!("columns.in").to_vec()),
        (1, vec![Track::MinMax(Breadth::FitRem(0.5), Breadth::Percent(-37))]),
    ] {
        rows.insert(id, tracks);
    }
    for map in [BTreeMap::new(), rows] {
        for key in [0, 1, 2, 16, 17, 18, u32::MAX - 1, u32::MAX] {
            for (core, rem) in [(true, 0f32), (true, 17.5), (false, 16.)] {
                let mut input = vec![core as u32, key, rem.to_bits(), map.len() as u32];
                for (k, ts) in &map { input.extend([*k, ts.len() as u32]); }
                for ts in map.values() { input.extend(encode(ts)); }
                let answer = match probe_columns(core, map.clone(), key, rem) {
                    Err(msg) => {
                        assert_eq!(msg, "grid templates require the core layout driver");
                        vec![4]
                    }
                    Ok(None) => vec![0],
                    Ok(Some((fixed, repeat))) => {
                        let mut dst = vec![1];
                        dst.extend(track_words(fixed, repeat));
                        dst
                    }
                };
                emit(20, &input, &answer);
            }
        }
    }
}
