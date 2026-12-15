//! Full caller comparison. Built against stock and the adapter separately.
#[cfg(meter)]
mod memory;
use exact_layout::*;
use exact_text::{
    items::Items,
    lines::{Prepared, Settings},
};
use std::hint::black_box;
use std::io::Write;

fn main() {
    let mut direction = Direction::Ltr;
    let mut inputs = vec![];
    let corpus = include_str!(concat!(env!("RUST_TREE"), "/text/engine/tests/breaks.txt"));
    for line in corpus.lines() {
        if let Some(header) = line.strip_prefix("@ ") {
            direction = if header.split(' ').nth(2) == Some("rtl") {
                Direction::Rtl
            } else {
                Direction::Ltr
            };
        } else if !(line.is_empty() || line.starts_with(['#', '='])) {
            inputs.push((Items::plain(line), direction));
        }
    }
    assert_eq!(inputs.len(), 271);
    let styles = [TextStyle {
        font: FontStyle {
            size: 17.,
            ..Default::default()
        },
        ..Default::default()
    }];
    let execute = |mut out: Option<&mut std::io::BufWriter<std::fs::File>>| {
        let mut shaper = DeterministicShaper::default();
        let mut count = 0;
        for (items, direction) in &inputs {
            let settings = Settings {
                width: LayoutUnit::from_f64(320., Rounding::Trunc).unwrap(),
                direction: *direction,
                ..Default::default()
            };
            let mut p = Prepared::new(black_box(items), &styles, settings, &mut shaper).unwrap();
            let lines = p.layout(&mut shaper, None);
            if let Some(file) = &mut out {
                writeln!(file, "{lines:?}").unwrap();
            }
            count += black_box(lines).len();
        }
        count
    };
    if let Some(path) = std::env::args().nth(1) {
        let mut file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        println!("{}", execute(Some(&mut file)));
        file.flush().unwrap();
        return;
    }
    let count = execute(None);
    #[cfg(meter)]
    let result = memory::peak(|| assert_eq!(execute(None), count));
    #[cfg(not(meter))]
    let result = {
        let start = std::time::Instant::now();
        assert_eq!(execute(None), count);
        start.elapsed().as_nanos()
    };
    println!("{result}");
}
