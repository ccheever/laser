use std::hint::black_box;
use std::time::Instant;
use contract_lower as _;

include!("original.rs");

fn main() {
    let mut cases = vec![];
    let mut add = |pattern: &str, path: &str| {
        let mut ps = vec![];
        for (i, t) in pattern.split('*').enumerate() {
            if i != 0 { ps.push(Piece::Hole); }
            if !t.is_empty() { ps.push(Piece::Text(t.into())); }
        }
        let mask = pattern.bytes().map(|b| if b == b'*' {255} else {b}).collect::<Vec<_>>();
        cases.push((ps, mask, path.to_owned()));
    };
    include!("harvest.rs");
    for p in ["*", "**", "a", "a*", "*a", "a*b*c", "a**b*", "*/é*.wav", "ab*ab", "abc*de*"] {
        for path in ["", "a", "ab", "abab", "abc", "abbbbc", "x/é.wav", "abcde", "abxyz", "aba"] {
            add(p, path);
        }
    }
    let mut seed = 813u32;
    let mut word = || {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (0..1+(seed%9)).map(|_| {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            [ 'a', 'b', '*', 'é' ][(seed>>30) as usize]
        }).collect::<String>()
    };
    for _ in 0..64 {
        add(&word(), &word().replace('*', ""));
    }
    for (ps, mask, path) in &cases {
        let expected = fits(ps, path);
        if !cfg!(bench) {
            let hex = |s: &[u8]| s.iter().map(|b| format!("{b:02x}")).collect::<String>();
            println!("fits\t{}\t{}\t{expected}", hex(mask), hex(path.as_bytes()));
        }
    }
    #[cfg(bench)] {
        let hits=cases.iter().filter(|(ps,_,path)|fits(ps,path)).count()*2000;
        for round in 0..11 {
            for step in 0..3 {
                let k=step<2 && (round+step)%2==1;
                let start=Instant::now();
                let mut n=0;
                for _ in 0..2000 {
                    for (ps, mask, path) in black_box(&cases) {
                        let hit = if k { k_fits(mask, path.as_bytes()) } else { fits(ps,path) };
                        n+=black_box(hit) as usize;
                    }
                }
                let ns=start.elapsed().as_nanos();
                assert_eq!(n,hits);
                println!("{} {} {} {} {}", round, if k {"K"} else if step==2 {"RustRepeat"} else {"Rust"}, cases.len()*2000, ns, n);
            }
        }
    }
}
#[cfg(bench)]
#[path="abi/content.rs"]
mod api;
#[cfg(bench)]
fn k_fits(mask:&[u8],path:&[u8])->bool {
    api::cl_warnings_sound_fits(mask,path).unwrap()
}
