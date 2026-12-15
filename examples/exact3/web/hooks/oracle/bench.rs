#![allow(dead_code)]
mod events {
    pub mod reach {
        pub struct EdgeMargin;
    }
    include!(concat!(env!("TMPDIR"), "/replace.rs"));
}
mod emission {
    include!(concat!(env!("RUST_TREE"), "/web/src/control/emission.rs"));
}
include!(concat!(env!("TMPDIR"), "/abi/hooks.rs"));
use std::hint::black_box;
fn main() {
    writers();
    let template = "before/*control.visit*/after";
    let body = "if(n===active)last=n;else edit(n);";
    let mut pairs = vec![];
    pairs.extend(5u32.to_le_bytes());
    pairs.extend((body.len() as u32).to_le_bytes());
    pairs.extend(b"visit");
    pairs.extend(body.as_bytes());
    let mut dst = [0u8; 128];
    let expected = emission::parts(template, &[("visit", body)]).unwrap();
    for round in 0..6 {
        for k in [round % 2 == 0, round % 2 == 1] {
            let t = std::time::Instant::now();
            for _ in 0..10000 {
                if k {
                    let n = web_hooks_parts(
                        black_box(template.as_bytes()),
                        black_box(&pairs),
                        &mut dst,
                    )
                    .unwrap();
                    assert_eq!(&dst[..n as usize], expected.as_bytes());
                } else {
                    assert_eq!(
                        emission::parts(black_box(template), black_box(&[("visit", body)]))
                            .unwrap(),
                        expected
                    );
                }
            }
            println!(
                "visit 10000 {round} {} {} ns",
                if k { "K" } else { "Rust" },
                t.elapsed().as_nanos()
            );
        }
    }
}

mod admission {
    pub fn writer() {}
}
use emission::{owned, parts, RowHooks};
include!(concat!(env!("TMPDIR"), "/control.rs"));
fn writers() {
    const MASK: u64 = 0x0fffdfffffff;
    let h = hot(MASK);
    let mut d = vec![0; 16384];
    let reference = || {
        let row = black_box(&h).rows("end;", true);
        [
            h.activation().unwrap(),
            h.bootstrap(true, true).unwrap(),
            row.attrs,
            row.record,
            row.binding,
            row.rebind.unwrap_or_default(),
            row.listeners,
            row.press.into(),
            row.click.into(),
            row.retire,
        ]
    };
    let expected = reference();
    for round in 0..6 {
        for lang in if round % 2 == 0 {
            ["K", "Rust", "batch", "repeat"]
        } else {
            ["Rust", "K", "repeat", "batch"]
        } {
            let t = std::time::Instant::now();
            for _ in 0..1000 {
                let got = if lang == "K" {
                    std::array::from_fn(|i| {
                        let mask = black_box(MASK);
                        let n = match i {
                            0 => web_control_emit(8, mask, 1, &[], &[], &[], &mut d),
                            1 => web_control_emit(9, mask, 3, &[], &[], &[], &mut d),
                            _ => web_hooks_rows(mask, 5, (i - 2) as u32, b"end;", &mut d),
                        }
                        .unwrap();
                        String::from_utf8(d[..n as usize].to_vec()).unwrap()
                    })
                } else if lang == "batch" {
                    let mask = black_box(MASK);
                    let mut spans = [0; 13];
                    let mut got: [String; 10] = std::array::from_fn(|_| String::new());
                    for (i, mode) in [1, 3].into_iter().enumerate() {
                        let n = web_control_emit(8 + i as u32, mask, mode, &[], &[], &[], &mut d)
                            .unwrap();
                        got[i] = String::from_utf8(d[..n as usize].to_vec()).unwrap();
                    }
                    let n = web_hooks_row_batch(mask, 5, 1, b"end;", &mut spans, &mut d).unwrap();
                    assert_eq!(n, i64::from(spans[8]));
                    for i in 0..8 {
                        got[i + 2] =
                            String::from_utf8(d[spans[i] as usize..spans[i + 1] as usize].to_vec())
                                .unwrap();
                    }
                    got
                } else {
                    reference()
                };
                assert_eq!(got, expected);
            }
            println!("writers 1000 {round} {lang} {} ns", t.elapsed().as_nanos());
        }
    }
}
