mod topology {
    include!(env!("FIELD_SOURCE"));
}
use topology::Field;
use std::hint::black_box;
use std::time::Instant;

fn reference(bytes: &[u8]) -> i32 {
    match std::str::from_utf8(bytes) {
        Ok(name) => Field::named(name).map_or(-1, |f| f as i32),
        Err(_) => -2,
    }
}

fn main() {
    let mut names: Vec<Vec<u8>> = include_str!(env!("FIELD_NAMES"))
        .lines().map(|x| x.as_bytes().to_vec()).collect();
    names.extend([vec![], vec![255], "é".as_bytes().to_vec()]);
    let mut seed = 1879u32;
    for i in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut s = names[i % 6].clone();
        let j = seed as usize % s.len();
        s[j] ^= (seed >> 24) as u8;
        names.push(s);
    }
    if std::env::args().len() == 1 {
        // Keep the paired timing corpus stable. Exercise both sides of
        // every exact length guard in the differential replay.
        for name in names[..6].to_vec() {
            names.push(name[..name.len()-1].to_vec());
            for suffix in [b's', b' ', 0, 255] {
                let mut longer=name.clone();
                longer.push(suffix);
                names.push(longer);
            }
        }
        names.push(b" devicePosture".to_vec());
        names.push(b"device\xc3Posture".to_vec());
        for s in names {
            println!("{}\t{}", s.iter().map(|b| format!("{b:02x}")).collect::<String>(), reference(&s));
        }
        return;
    }
    #[cfg(bench)]
    {
        mod k { include!(env!("ABI")); }
        let time = |laser: bool| {
            let start = Instant::now();
            let mut sum = 0i64;
            for _ in 0..3000 {
                for name in &names {
                    let b = black_box(name.as_slice());
                    sum += i64::from(if laser { k::web_viewport_field(b).unwrap() } else { reference(b) });
                }
            }
            (start.elapsed().as_nanos(), black_box(sum))
        };
        for i in 0..21 {
            let mut pair = [time(i%2==0), time(i%2!=0)];
            if i%2==0 {pair.reverse();}
            let control = time(false);
            assert_eq!(pair[0].1, pair[1].1);
            println!("{} {} {} {} {}", names.len()*3000, names.iter().map(Vec::len).sum::<usize>(), pair[0].0, pair[1].0, control.0);
        }
    }
}
