use std::{hint::black_box, time::Instant};

fn main() {
    let file = contract_syntax::parse(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../corpus/origin-collection.contract"
    )))
    .unwrap();
    let d = &file.collections()[0];
    let span = d.span;
    let input = [0, span.source_id, span.line, span.col, span.end_col, 0];
    let expected = contract_lower::check_collection_port(&file).unwrap_err();
    let k = || {
        let mut bytes = vec![0; 128];
        let mut row = [0; 9];
        assert_eq!(
            cl_ffi::cl_check_collection_port(
                black_box(&input),
                d.name.as_bytes(),
                b"",
                &mut bytes,
                &mut row
            )
            .unwrap(),
            1
        );
        assert_eq!(&bytes[..row[1] as usize], expected.id.as_bytes());
        assert_eq!(
            &bytes[row[2] as usize..row[3] as usize],
            expected.message.as_bytes()
        );
        assert_eq!(&row[4..], &input[1..]);
    };
    let rust = || {
        assert_eq!(
            contract_lower::check_collection_port(black_box(&file)).unwrap_err(),
            expected
        );
    };
    println!("pair,first,rust_ns,k_ns");
    let time = |f: &dyn Fn()| {
        let start = Instant::now();
        for _ in 0..50000 {
            f()
        }
        start.elapsed().as_nanos()
    };
    for i in 0..9 {
        if i % 2 == 0 {
            println!("{i},rust,{},{}", time(&rust), time(&k));
        } else {
            let b = time(&k);
            println!("{i},k,{},{}", time(&rust), b);
        }
    }
}
