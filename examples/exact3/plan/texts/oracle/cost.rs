use exact_plan::{
    i18n::pseudo_localize,
    surface_arguments::{record, record_len},
};
use std::{hint::black_box, time::Instant};
mod k {
    include!(env!("PLAN_BINDINGS"));
}

mod strings {
    pub mod wasm {
        include!(env!("PLAN_WASM"));
    }
}
mod client {
    include!(env!("PLAN_MARKER"));
    include!("adapter/records.rs");
}

fn add(v: &mut Vec<u8>, s: &str) {
    v.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    v.extend(s.as_bytes());
}
fn main() {
    const VALUE: &str = "Save {count} items";
    const FIELDS: &[(&str, ())] = &[("count", ()), ("session_carry", ())];
    const SIZE: usize = record_len("dice", FIELDS);
    let expected = pseudo_localize(VALUE);
    let product: [u8; SIZE] = record("dice", FIELDS);
    eprintln!(
        "Rust string capacity {} record bytes {}",
        expected.capacity(),
        SIZE
    );
    println!("probe,pair,rust_ns,k_ns,control_rust_ns");
    assert_eq!(client::record_len("dice", FIELDS), SIZE);
    for op in [13, 19, 119] {
        let run = |laser: bool| {
            let now = Instant::now();
            for _ in 0..20000 {
                let tag = black_box(op);
                if tag == 13 {
                    let s = black_box(VALUE);
                    let result = if laser {
                        let mut x = Vec::new();
                        add(&mut x, s);
                        let mut y = vec![0; 64];
                        let n = k::plan_texts_call(13, &x, &mut y).unwrap();
                        y.truncate(n as usize);
                        String::from_utf8(y).unwrap()
                    } else {
                        pseudo_localize(s)
                    };
                    assert_eq!(black_box(&result), &expected);
                } else {
                    let name = black_box("dice");
                    let fields = black_box(FIELDS);
                    let mut buf = [0; SIZE];
                    if laser && tag == 119 {
                        buf = client::record(name, fields);
                    } else if laser {
                        let mut x = Vec::new();
                        add(&mut x, name);
                        x.extend(u32::try_from(fields.len()).unwrap().to_le_bytes());
                        for (s, _) in fields {
                            add(&mut x, s)
                        }
                        assert_eq!(
                            k::plan_texts_call(19, &x, &mut buf),
                            Ok(u32::try_from(SIZE).unwrap())
                        );
                    } else {
                        buf = record(name, fields)
                    }
                    assert_eq!(black_box(buf), product);
                }
            }
            now.elapsed().as_nanos()
        };
        run(false);
        run(true);
        for i in 0..15 {
            let a = run(i % 2 == 1);
            let b = run(i % 2 == 0);
            let (r, k) = if i % 2 == 1 { (b, a) } else { (a, b) };
            println!("{op},{i},{r},{k},{}", run(false));
        }
    }
}
