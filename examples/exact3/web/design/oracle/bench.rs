include!("private.rs");

mod integrated {
    use design as k;
    include!("adapter_fn.rs");
}

use std::{hint::black_box, time::Instant};

#[inline(never)]
fn borrowed(flat: bool, dst: &mut [u8]) -> usize {
    let (name, site) = if flat {
        (" retainedRegion", ",site")
    } else {
        ("", "")
    };
    let parts = [
        "function", name, "(id,key,visible,version,compute,members", site,
        "){\nreturn region(id,key,visible||(typeof hostReading!=='undefined'&&hostReading&&regionCache.has(id+'|'+key)),version,compute,members",
        site, ");\n}",
    ];
    let n = parts.iter().map(|s| s.len()).sum::<usize>();
    if n > dst.len() {
        return 0;
    }
    let mut pos = 0;
    for part in parts {
        dst[pos..pos + part.len()].copy_from_slice(part.as_bytes());
        pos += part.len();
    }
    n
}

fn sample(which: usize) -> u128 {
    let mut dst = [0; 256];
    let start = Instant::now();
    for j in 0..50000 {
        let flat = black_box(j % 2 == 0);
        if which == 3 {
            black_box(integrated::retained(flat));
        } else if which == 2 {
            black_box(retained(flat));
        } else {
            let n = if which == 1 {
                design::web_design_retained(flat as u8, &mut dst).unwrap() as usize
            } else {
                borrowed(flat, &mut dst)
            };
            black_box(&dst[..n]);
        }
    }
    start.elapsed().as_nanos()
}

fn main() {
    for flat in [true, false] {
        assert_eq!(integrated::retained(flat), retained(flat));
        let mut dst = [0; 256];
        let n = borrowed(flat, &mut dst);
        assert_eq!(&dst[..n], retained(flat).as_bytes());
        let m = design::web_design_retained(flat as u8, &mut dst).unwrap();
        assert_eq!(n, m as usize);
        assert_eq!(&dst[..n], retained(flat).as_bytes());
    }
    for i in 0..13 {
        let mut times = [0; 5];
        for j in 0..5 {
            let k = if i % 2 == 0 { j } else { 4 - j };
            times[k] = sample(k % 4);
        }
        println!("{times:?}");
    }
}
