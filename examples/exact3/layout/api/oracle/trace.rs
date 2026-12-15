// Scratch instrumentation. The test runner keeps one named thread per case.
// Deduplicate identical calls within a thread. Only pure, fully specified
// operations are combined. Stateful inputs include pre- and post-state.
use crate::*;
use std::cell::RefCell;
use std::collections::HashSet;
use std::fs::OpenOptions;
use std::io::Write;
thread_local! {
    static SEEN: RefCell<HashSet<Vec<u32>>> = RefCell::new(HashSet::new());
}

pub fn save(words: &[u32]) {
    if !SEEN.with(|set| {
        let mut set = set.borrow_mut();
        if set.contains(words) {
            return false;
        }
        set.insert(words.to_vec())
    }) {
        return;
    }
    let Ok(path) = std::env::var("LA_LOG") else {
        return;
    };
    let text = words
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(" ");
    let line = format!(
        "{}\t{}\n",
        std::thread::current().name().unwrap_or("main"),
        text
    );
    OpenOptions::new()
        .append(true)
        .open(path)
        .unwrap()
        .write_all(line.as_bytes())
        .unwrap();
}

pub fn baseline(b: Baselines, last: bool, container: u32, item: u32, height: u32) {
    save(&[
        5,
        b.first.is_some() as u32,
        b.first.unwrap_or_default().raw() as u32,
        b.last.is_some() as u32,
        b.last.unwrap_or_default().raw() as u32,
        last as u32,
        container,
        item,
        height,
    ]);
}

fn push(words: &mut Vec<u32>, n: u64) {
    words.extend([n as u32, (n >> 32) as u32]);
}
pub fn deps(a: SubtreeDeps, b: SubtreeDeps, c: SubtreeDeps, d: SubtreeDeps) {
    let mut words = vec![8];
    for x in [a, b, c, d] {
        for n in [
            x.percentage[0],
            x.percentage[1],
            x.calc[0],
            x.calc[1],
            x.available_block,
            x.viewport,
            x.clearance,
            x.nan_lengths,
        ] {
            push(&mut words, n);
        }
    }
    save(&words);
}
pub fn hints(a: SubtreeHints, b: SubtreeHints, c: SubtreeHints, d: SubtreeHints) {
    let mut words = vec![9];
    for x in [a, b, c, d] {
        push(&mut words, x.unproven_natural_height);
        push(&mut words, x.intrinsic_depends_on_block);
        words.push(x.node_flags as u32);
    }
    save(&words);
}
pub fn host(axes: [HostAxis; 2], reply: Result<LeafMetrics, LeafFailure>) {
    let mut w = vec![1, axes[0] as u32, axes[1] as u32];
    let m = reply.unwrap_or(LeafMetrics::fixed([LayoutUnit::ZERO; 2]));
    w.extend(m.size.map(|x| x.raw() as u32));
    for v in m.contributions {
        w.extend([v.min_content.raw() as u32, v.max_content.raw() as u32]);
    }
    w.push(m.ratio.is_some() as u32);
    push(&mut w, m.ratio.unwrap_or_default().to_bits());
    w.push(reply.err().map_or(0, |e| 1 + e as u32));
    save(&w);
}
pub fn used(
    axes: [HostAxis; 2],
    extent: [LayoutUnit; 2],
    rect: LayoutRect,
    margin: [LayoutUnit; 2],
) {
    let x = extent[0].raw() as u32;
    let y = extent[1].raw() as u32;
    let mut w = vec![
        1,
        axes[0] as u32,
        axes[1] as u32,
        x,
        y,
        x,
        x,
        y,
        y,
        0,
        0,
        0,
        0,
    ];
    w.extend(
        [
            rect.x,
            rect.y,
            rect.width,
            rect.height,
            margin[0],
            margin[1],
        ]
        .map(|x| x.raw() as u32),
    );
    save(&w);
}

pub fn equal(a: SubtreeHints, b: SubtreeHints, equal: bool) {
    let mut words = vec![13];
    for x in [a, b] {
        push(&mut words, x.unproven_natural_height);
        push(&mut words, x.intrinsic_depends_on_block);
        words.push(x.node_flags as u32);
    }
    words.push(equal as u32);
    save(&words);
}

pub fn valid(m: LeafMetrics, known: [Option<LayoutUnit>; 2], answer: bool) {
    let mut w = vec![16];
    w.extend(m.size.map(|x| x.raw() as u32));
    for v in m.contributions {
        w.extend([v.min_content.raw() as u32, v.max_content.raw() as u32]);
    }
    w.push(m.ratio.is_some() as u32);
    push(&mut w, m.ratio.unwrap_or_default().to_bits());
    for x in known {
        w.extend([x.is_some() as u32, x.unwrap_or_default().raw() as u32]);
    }
    w.push(answer as u32);
    save(&w);
}

thread_local! {
    static LOOKUPS: RefCell<Vec<(LengthValue, Option<LayoutUnit>)>> = const { RefCell::new(Vec::new()) };
}
pub fn lookup(length: LengthValue, basis: Option<LayoutUnit>) {
    LOOKUPS.with(|l| l.borrow_mut().push((length, basis)));
}
pub fn take() -> Vec<(LengthValue, Option<LayoutUnit>)> {
    LOOKUPS.take()
}
