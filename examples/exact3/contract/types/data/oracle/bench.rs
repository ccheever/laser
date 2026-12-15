use contract_syntax::ast::vnext::{LoadedDataFile, StaticDataFormat};
use std::hint::black_box;
use std::time::Instant;
include!("meter.rs");

#[cfg(not(joined))]
macro_rules! section {
    ($lib:ident,$file:expr) => {{
        |_i: usize| {
            let mut shapes = $lib::Shapes::default();
            $lib::measure_data(black_box($file), &mut shapes).unwrap();
            let bytes = &shapes.static_data["item"].1;
            let result = bytes.len() as u64;
            black_box(shapes);
            result
        }
    }};
}
macro_rules! checker {
    ($lib:ident,$file:expr) => {{
        |_i: usize| {
            let checked = $lib::check(black_box($file), |_| false).unwrap();
            let result = checked.types.shapes.static_data["item"].1.len() as u64;
            black_box(checked);
            result
        }
    }};
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let values = format!(
        "[{}]",
        (0..32)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
    let ty = if mode == "text" { "string" } else { "number[]" };
    let body = if mode.ends_with("inline") {
        format!("= {values}")
    } else {
        "from \"./data.json\"".into()
    };
    let mut file = contract_syntax::parse(&format!(
        "data item: {ty} {body}\ncomponent App:\n  view:\n    text \"ok\"\n"
    ))
    .unwrap();
    if !mode.ends_with("inline") {
        file.names.vnext_mut().data_decls[0].loaded = Some(LoadedDataFile {
            format: if mode == "text" {
                StaticDataFormat::Text
            } else {
                StaticDataFormat::Json
            },
            display_path: "data.json".into(),
            text: values.into(),
        });
    }
    if mode.starts_with("checker") {
        sample(
            &mode,
            checker!(contract_types, &file),
            checker!(adapted, &file),
        )
    } else {
        #[cfg(not(joined))]
        sample(&mode, section!(original, &file), section!(adapted, &file))
    }
}
fn sample(_name: &str, stock: impl Fn(usize) -> u64, adapted: impl Fn(usize) -> u64) {
    let arms: [&dyn Fn(usize) -> u64; 3] = [&stock, &stock, &adapted];
    for j in 0..4 {
        assert_eq!(stock(j), adapted(j));
    }
    for i in 0..if cfg!(trace) { 1 } else { 24 } {
        let mut samples = [0; 3];
        for j in 0..3 {
            let at = (i + j) % 3;
            let f = black_box(arms[at]);
            #[cfg(trace)]
            let before = trace::snapshot();
            let start = Instant::now();
            for k in 0..if cfg!(trace) {
                4
            } else if _name.starts_with("checker") {
                64
            } else {
                256
            } {
                black_box(f(k));
            }
            samples[at] = start.elapsed().as_nanos();
            #[cfg(trace)]
            {
                let after = trace::snapshot();
                println!(
                    "{_name} arm {at} allocations {} bytes {} per four calls",
                    after.0 - before.0,
                    after.1 - before.1
                );
            }
        }
        if i >= 3 {
            println!("{} {} {}", samples[0], samples[1], samples[2]);
        }
    }
}
