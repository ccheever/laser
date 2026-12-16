
fn main() {
    use exact_text::lines::BreakFilter::*;
    use std::hint::black_box;
    use std::time::Instant;
    let inputs = paragraphs();
    let styles = [TextStyle {
        font: FontStyle { size: 17., ..Default::default() },
        ..Default::default()
    }];
    let mut shaper = DeterministicShaper::default();
    let mut build = || {
        inputs.iter().map(|(items, direction)| {
            let settings = Settings {
                width: LayoutUnit::from_raw(320 * 64),
                direction: *direction,
                ..Default::default()
            };
            Prepared::new(items, &styles, settings, &mut shaper).unwrap()
        }).collect::<Vec<_>>()
    };
    drop(build());
    let bytes = || LIVE_BYTES.load(Ordering::Relaxed);
    let before = bytes();
    let now = Instant::now();
    let mut cores = black_box(build());
    let corpus = now.elapsed().as_nanos();
    let retained = bytes() - before;
    let estimate: usize = cores.iter().map(|p| p.estimated_bytes()).sum();
    let before = bytes();
    let mut total = 0i64;
    let now = Instant::now();
    for _ in 0..256 {
        for p in &mut cores {
            for f in [MinContent, Layout, MaxContent, Layout] {
                p.set_filter(black_box(f));
                total += black_box(p.offer()).width.raw() as i64;
            }
        }
    }
    let switches = now.elapsed().as_nanos();
    let delta = bytes() - before;
    let before = bytes();
    let now = Instant::now();
    let mut queries = 0u64;
    for _ in 0..8 {
        for p in &cores {
            queries += black_box(p).te_readers_measure();
        }
    }
    let readers = now.elapsed().as_nanos();
    let reader_delta = bytes() - before;
    println!("{corpus} {switches} {readers} {retained} {delta} {reader_delta} {estimate} {total} {queries} {}", cores.len());
}
