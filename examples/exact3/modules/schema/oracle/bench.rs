use std::{hint::black_box, time::Instant};
fn pascal(input: &str) -> String {
    let mut bytes = vec![0; input.len()];
    let n = k::ms_pascal_slug(input.as_bytes(), &mut bytes).unwrap();
    bytes.truncate(usize::try_from(n).unwrap());
    String::from_utf8(bytes).unwrap()
}

fn main() {
    let names = ["@exact/media", "local/scan-kit", "a-1", "déjà_vu", "ExactModules"];
    let rust = exact_module_schema::codegen::pascal_slug;
    for s in names {
        assert_eq!(pascal(s), rust(s));
    }
    let call: fn(&str) -> String = if std::env::args().nth(1).unwrap() == "k" { pascal } else { rust };
    let start = Instant::now();
    for _ in 0..100_000 {
        for s in names {
            black_box(call(black_box(s)));
        }
    }
    println!("{}", start.elapsed().as_nanos());
}
