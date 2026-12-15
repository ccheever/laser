mod sweep;
mod k {
    include!(concat!(env!("S"), "/out/ce.rs"));
}
use exact_core_eval::strings;
fn random(seed: &mut u64) -> u32 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed >> 32) as u32
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        return bench();
    }
    if std::env::args().nth(1).as_deref() == Some("dates") {
        return sweep::dates();
    }
    sweep::run();
    locale_diff();
    numbers();
    strings_diff();
    let mut seed = 41;
    for _ in 0..4096 {
        let mut word = || {
            (0..random(&mut seed) % 16)
                .map(|_| char::from_u32(random(&mut seed) % 0x110000).unwrap_or('x'))
                .collect::<String>()
        };
        let (a, b) = (word(), word());
        assert_eq!(
            k::ce_order(a.as_bytes(), b.as_bytes()).unwrap(),
            strings::order(&a, &b) as i32
        );
    }
    println!("4096 order pairs");
}
fn strings_diff() {
    let mut seed = 73;
    let mut buf = vec![0; 1 << 20];
    let mut ends = [0; 64];
    for _ in 0..2048 {
        let mut word = |n| {
            (0..random(&mut seed) % n)
                .map(|_| ['a', 'b', 'é', '😀', '峰', '$', '\0'][(random(&mut seed) % 7) as usize])
                .collect::<String>()
        };
        let (a, b) = (word(24), word(4));
        let (s, t) = (a.as_bytes(), b.as_bytes());
        assert_eq!(
            k::ce_index_of(s, t).unwrap() as f64,
            strings::index_of(&a, &b)
        );
        let want = strings::split(&a, &b);
        assert_eq!(
            k::ce_split(s, t, &mut buf, &mut ends).unwrap() as usize,
            want.len()
        );
        let mut off = 0;
        for (i, x) in want.iter().enumerate() {
            assert_eq!(&buf[off..ends[i] as usize], x.as_bytes());
            off = ends[i] as usize;
        }
        let x = (random(&mut seed) % 100) as f64 / 2. - 25.;
        let y = (random(&mut seed) % 100) as f64 / 2. - 25.;
        let n = k::ce_slice(s, x, y, &mut buf).unwrap();
        assert_eq!(&buf[..n as usize], strings::slice(&a, x, y).as_bytes());
        let repl = ["$&", "$`$'", "-", "$$", "$'x$`", "😀", ""][(random(&mut seed) % 7) as usize];
        let limit = random(&mut seed) % 256;
        let n = k::ce_replace_all(s, t, repl.as_bytes(), limit as u64, &mut buf).unwrap();
        match strings::replace_all(&a, &b, repl, limit as usize) {
            Ok(x) => assert_eq!(&buf[..n as usize], x.as_bytes()),
            Err(_) => assert_eq!(n, u32::MAX - 1),
        }
    }
    let x = "x".repeat(10000);
    assert_eq!(
        k::ce_replace_all(x.as_bytes(), b"", b"$`$'", 1 << 20, &mut buf).unwrap(),
        u32::MAX - 1
    );
    assert!(strings::replace_all(&x, "", "$`$'", 1 << 20).is_err());
    println!("2048 search/split/slice/replace tuples and quadratic refusal");
}
fn numbers() {
    use exact_core_eval::{format, format_number};
    use exact_plan::Value;
    let mut seed = 137;
    let mut dst = [0; 800];
    for bits in [
        0,
        1,
        2,
        0x8000000000000000,
        0x7fefffffffffffff,
        0x7ff0000000000000,
        0xffffffffffffffff,
        0x0010000000000000,
        1469358899709795.25f64.to_bits(),
    ]
    .into_iter()
    .chain((0..4096).map(|_| (random(&mut seed) as u64) << 32 | random(&mut seed) as u64))
    {
        let n = f64::from_bits(bits);
        for mode in 0..4 {
            let p = bits as u32 % (if mode == 3 { 21 } else { 101 });
            let args = [Value::Number(n), Value::Number(p as f64)];
            let want = match mode {
                0 => format_number(n),
                1 => {
                    if n.is_finite() {
                        if n == 0. {
                            "0".into()
                        } else {
                            n.to_string()
                        }
                    } else {
                        format_number(n)
                    }
                }
                2 => format::fixed(&args).unwrap().as_str().unwrap().into(),
                _ => format::decimal(&args).unwrap().as_str().unwrap().into(),
            };
            let len = k::ce_numeric(bits, mode, p, &mut dst).unwrap();
            assert_eq!(
                std::str::from_utf8(&dst[..len as usize]).unwrap(),
                want,
                "{n} {mode} {p}"
            );
        }
    }
    println!("4105 numeric inputs x 4 modes");
}
fn bench() {
    use std::{hint::black_box, time::Instant};
    let mut seed = 37;
    let pairs: Vec<_> = (0..1024)
        .map(|i| {
            let s = format!("prefix{}海", random(&mut seed));
            (
                s.clone() + if i % 2 == 0 { "😀" } else { "a" },
                s.as_str().to_owned() + "\u{e000}",
            )
        })
        .collect();
    let run = |laser| {
        let t = Instant::now();
        let mut total = 0i64;
        for _ in 0..64 {
            for (a, b) in black_box(&pairs) {
                let v = if laser {
                    k::ce_order(a.as_bytes(), b.as_bytes()).unwrap()
                } else {
                    strings::order(a, b) as i32
                };
                total += black_box(v) as i64
            }
        }
        (t.elapsed().as_nanos(), total)
    };
    println!("UTF-16 order 65536 pairs, rust_ns k_ns rust_repeat_ns");
    for i in 0..5 {
        let (a, b) = if i % 2 == 0 {
            (run(false), run(true))
        } else {
            let k = run(true);
            (run(false), k)
        };
        let c = run(false);
        assert_eq!(a.1, b.1);
        assert_eq!(a.1, c.1);
        println!("{} {} {}", a.0, b.0, c.0);
    }
}
fn locale_diff(){
    let mut dst=[0;4096];
    let mut errors=0;
    let mut total=0;
    for file in std::fs::read_dir(concat!(env!("S"),"/ref/vectors")).unwrap(){
        let file=file.unwrap().path();
        if !file.file_name().unwrap().to_str().unwrap().starts_with("fmt-")||file.extension().unwrap()!="bin"{continue}
        let data=std::fs::read(file.with_extension("data")).unwrap();
        let bytes=std::fs::read(&file).unwrap();
        let mut s=&bytes[..];
        let mut i=0;
        while !s.is_empty(){
            let f=s[4] as u32;
            let a=u32::from_le_bytes(s[28..32].try_into().unwrap()) as usize;
            let n=u32::from_le_bytes(s[40..44].try_into().unwrap()) as usize;
            let want=&s[44+a..44+a+n];
            let args=&s[44..44+a];
            let got=k::ce_format(f,args,&data,&mut dst).unwrap();
            if (s[20]==1 && got!=u32::MAX)||(s[20]==0 && dst.get(..got as usize)!=Some(want)){
                if errors<15 {eprintln!("{file:?} {i} {f} {} want {} got {got} {}",String::from_utf8_lossy(args),String::from_utf8_lossy(want),String::from_utf8_lossy(dst.get(..got as usize).unwrap_or(&[])))}
                errors+=1;
            }
            s=&s[44+a+n..];
            total+=1;
            i+=1
        }
    }
    println!("{total} formatter vectors, {errors} differences");
    assert_eq!(errors,0);
}
