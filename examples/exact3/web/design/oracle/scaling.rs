// Re-run the two workload shapes in the independent audit. The RSS
// measurement is per process, including the input and the adapter.
use std::hint::black_box;

macro_rules! exercise {
    () => {
        pub fn run(replace: bool, n: usize, part: &str) -> (usize, usize, usize) {
            let mut scripts = EditScripts::default();
            for i in 0..n {
                let file = if replace {
                    "a".to_owned()
                } else {
                    format!("route-{i}.js")
                };
                scripts.route(&file, [black_box(part), "", "", "", ""], None);
            }
            black_box(&scripts).work()
        }
    };
}

mod rust {
    use std::{collections::BTreeMap, sync::Arc};
    include!("stock_routes.rs");
    exercise!();
}

mod native {
    use std::sync::Arc;
    include!("storage.rs");
    exercise!();
}

fn portable(n: usize, part: &str) -> (usize, usize, usize) {
    let mut text = Vec::new();
    let mut rows = Vec::new();
    for i in 0..n {
        let file = format!("route-{i}.js");
        text.extend_from_slice(file.as_bytes());
        text.extend_from_slice(part.as_bytes());
        rows.extend([file.len() as u32, part.len() as u32, 0, 0, 0, 0, 0]);
    }
    let mut w = [0; 7];
    assert_eq!(
        design::web_design_scripts(&text, &rows, n as u32, 0, 1, &mut w).unwrap(),
        0
    );
    (w[0] as usize, w[1] as usize, w[2] as usize)
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let replace = args[2] == "replace";
    let n = args[3].parse::<usize>().unwrap();
    let part = "x".repeat(if replace { 1 << 20 } else { 1 });
    let t = std::time::Instant::now();
    let result = match args[1].as_str() {
        "rust" => rust::run(replace, n, &part),
        "native" => native::run(replace, n, &part),
        "portable" if !replace => portable(n, &part),
        _ => unreachable!(),
    };
    let elapsed = t.elapsed().as_nanos();
    let count = if replace && n > 0 { 1 } else { n };
    let size = count * part.len();
    assert_eq!(result, (count, size, size));
    println!("{elapsed}");
}
