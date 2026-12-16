// Post-lowering CSS publication. Use the production crossing and compare
// with the corresponding Vec and Option writes from Site::binding.
#[allow(dead_code)]
mod adapter {
    include!(env!("ADAPTER"));
}
use adapter::StyleRows;
use std::hint::black_box;

fn publish(use_k: bool, rounds: usize) -> StyleRows {
    let mut rows: StyleRows = (vec!["base".to_owned()], vec![], None, vec![]);
    for i in 0..rounds {
        let site = black_box(i as u32);
        let (writes, style, text) = black_box([
            (33, 7, "\"height:16px;\""),
            (2, 64, "v.ink"),
            (64, 19, "link(v.tint)"),
            (1, 63, "\"color:π;\""),
        ])[i % 4];
        let text = text.to_string();
        if use_k {
            rows = adapter::publish_style(
                writes,
                style,
                site,
                &text,
                &rows.0,
                &rows.1,
                rows.2.as_deref(),
                &rows.3,
            );
        } else {
            let (styles, live_styles, link_ink, paint_parts) = &mut rows;
            match writes {
                2 => live_styles.push((style, text)),
                64 => {
                    *link_ink = Some(text.clone());
                    styles.push(text);
                }
                _ => {
                    if writes == 33 {
                        paint_parts.push((site as usize, styles.len()));
                    }
                    styles.push(text);
                }
            }
        }
    }
    rows
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let use_k = args[2] == "k";
    let n: usize = args[3].parse().unwrap();
    let rounds = if cfg!(many_styles) { 32 } else { 4 };
    for i in 1..=rounds {
        assert_eq!(publish(true, i), publish(false, i));
    }
    let (mut checksum, mut largest, mut total) = (0u64, 0, 0);
    let start = std::time::Instant::now();
    for _ in 0..n {
        let (statics, live, ink, paint) = black_box(publish(use_k, rounds));
        let mut size = 0;
        for text in statics
            .iter()
            .chain(live.iter().map(|x| &x.1))
            .chain(ink.iter())
        {
            for byte in text.bytes() {
                checksum = checksum.wrapping_mul(31).wrapping_add(byte.into());
            }
            size += text.capacity();
        }
        for (style, _) in live {
            checksum = checksum.wrapping_mul(31).wrapping_add(style.into());
        }
        for (site, index) in paint {
            checksum = checksum
                .wrapping_mul(31)
                .wrapping_add((site + index) as u64);
        }
        largest = largest.max(size);
        total += size;
    }
    println!(
        "{} {checksum} {} {largest} {total}",
        start.elapsed().as_nanos(),
        n * rounds
    );
}
