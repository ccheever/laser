include!("row.rs");
mod k { include!("abi/watch.rs"); }

fn spans(value: &str) -> Vec<u32> {
    row_names(value).into_iter().flat_map(|s| {
        let p = s.as_ptr() as usize - value.as_ptr() as usize;
        [p as u32, (p + s.len()) as u32]
    }).collect()
}

fn main() {
    let cases = include!("inputs.rs");
    if std::env::args().nth(1).as_deref()==Some("bench") {
        let mut dst=[0;128];
        for round in 0..13 {
            let mut pair=[0;3];
            let mut check=[0;3];
            for j in 0..3 {
                let arm=(j+round)%3;
                let start=std::time::Instant::now();
                for _ in 0..10000 {
                    for value in cases {
                        let s=std::hint::black_box(value);
                        let n=if arm==1 {
                            k::cli_row_names(s.as_bytes(), &mut dst).unwrap() as usize
                        } else {
                            let v=spans(s);
                            dst[..v.len()].copy_from_slice(&v);
                            v.len()
                        };
                        check[arm]+=std::hint::black_box(&dst[..n]).iter().sum::<u32>();
                    }
                }
                pair[arm]=start.elapsed().as_nanos();
            }
            assert!(check[0]==check[1] && check[1]==check[2]);
            println!("{} {} {}", pair[0],pair[1],pair[2]);
        }
        return;
    }
    for value in cases {
        let ranges=spans(value);
        println!("{}\t{}",value.as_bytes().iter().map(|b|format!("{b:02x}")).collect::<String>(),
                 if ranges.is_empty() { "-".into() } else { ranges.iter().map(u32::to_string).collect::<Vec<_>>().join(",") });
    }
    let mut seed=0x5eedu32;
    let mut data=[0u8;64];
    let mut dst=[0;128];
    let grammar=b"a.z AZ_-012'0x9(\"a.)b,c,.//";
    let mut compared=0;
    for i in 0..1_000_000 {
        compared+=1;
        let n=i%65;
        for c in &mut data[..n] {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            *c=if seed%13==0 {(seed>>16) as u8} else { grammar[(seed>>16) as usize%grammar.len()] };
        }
        let src=&data[..n];
        let used=k::cli_row_names(src,&mut dst).unwrap();
        match std::str::from_utf8(src) {
            Ok(v)=>assert_eq!(dst.get(..used as usize),Some(spans(v).as_slice()),"{i}: {v:?}"),
            Err(_)=>assert_eq!(used,-2,"{i}: {src:?}"),
        }
    }
    eprintln!("compared {compared} row values");
}
