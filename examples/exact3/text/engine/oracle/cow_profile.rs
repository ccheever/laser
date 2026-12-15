// Isolate the cost of the two calls for dirty strings, including allocation,
// the final UTF-8 check, and drop. Use the integrated forwarding code verbatim.
extern crate alloc;
#[cfg(meter)]
mod memory;
use exact_text::whitespace::collapse_normal;
use std::{borrow::Cow, hint::black_box};

#[allow(dead_code)]
mod integrated {
    use exact_layout::WhiteSpace;
    use exact_text::whitespace::Trailing;
    include!("../flow/oracle/adapter/whitespace.rs");
}

// Experimental adapter. The same K function still decides whether to borrow.
fn eager(s: &str) -> Cow<'_, str> {
    let mut bytes = vec![0; s.len()];
    match engine_k::te_collapse_normal(s.as_bytes(), &mut bytes).unwrap() {
        -3 => Cow::Borrowed(s),
        n => {
            bytes.truncate(usize::try_from(n).expect("collapse refused"));
            Cow::Owned(String::from_utf8(bytes).unwrap())
        }
    }
}

type Path = fn(&str) -> Cow<'_, str>;
fn measure(path: Path, data: &[String]) -> usize {
    let task = || {
        for s in data {
            black_box(path(black_box(s)));
        }
    };
    task();
    #[cfg(meter)]
    {
        memory::peak(task)
    }
    #[cfg(not(meter))]
    {
        let start = std::time::Instant::now();
        for _ in 0..4 {
            task();
        }
        start.elapsed().as_nanos() as usize
    }
}

fn main() {
    let corpus = include_str!(concat!(env!("RUST_TREE"), "/text/engine/tests/breaks.txt"));
    let dirty: Vec<_> = corpus
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with(['#', '@', '=']))
        .map(|line| format!(" {line}\r\n\u{200e}  x "))
        .collect();
    let clean: Vec<_> = dirty.iter().map(|s| "a".repeat(s.len())).collect();
    for (label, data) in [("dirty", dirty), ("clean", clean)] {
        let mut copied = 0;
        for input in &data {
            let expected = collapse_normal(input);
            let copy = matches!(expected, Cow::Owned(_));
            copied += usize::from(copy);
            for actual in [integrated::collapse_normal(input), eager(input)] {
                assert_eq!(copy, matches!(actual, Cow::Owned(_)));
                assert_eq!(expected, actual);
            }
        }
        println!("inputs {label} {} {copied}", data.len());
        let paths: [Path; 4] = [
            collapse_normal,
            integrated::collapse_normal,
            eager,
            collapse_normal,
        ];
        for i in 0..21 {
            let mut row = [0; 4];
            for j in 0..4 {
                let at = if i % 2 == 0 { j } else { 3 - j };
                row[at] = measure(paths[at], &data);
            }
            println!("row {label} {} {} {} {}", row[0], row[1], row[2], row[3]);
        }
    }
}
