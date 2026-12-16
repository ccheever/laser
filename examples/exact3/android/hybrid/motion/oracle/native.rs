use exact_motion::gesture::{ReorderHandleDesc, ReorderListDesc, ReorderSlot};
use std::hint::black_box;
mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}
include!("ah_decode.rs");
include!("ah_members.rs");
type Frame = Option<(Vec<ReorderListDesc>, Vec<ReorderHandleDesc>)>;
fn push(b: &mut Vec<u8>, n: u32) {
    b.extend_from_slice(&n.to_le_bytes());
}
fn put(b: &mut Vec<u8>, s: &[u8]) {
    push(b, s.len() as u32);
    b.extend_from_slice(s);
}
fn bits(v: f64) -> u32 {
    if v.is_nan() {
        0x7fc00000
    } else {
        (v as f32).to_bits()
    }
}
pub(crate) fn canonical(frame: &Frame) -> Vec<u8> {
    let mut b = Vec::new();
    let Some((ls, hs)) = frame else { return b };
    push(&mut b, ls.len() as u32);
    for l in ls {
        push(&mut b, l.list_node as u32);
        push(&mut b, l.total_count as u32);
        assert_eq!(bits(l.document_x), bits(l.viewport_origin[0]));
        assert_eq!((l.first_y, l.top_clip), (0., 0.));
        for v in [
            l.viewport_origin[0],
            l.viewport_origin[1],
            l.viewport_size[0],
            l.viewport_size[1],
            l.scroll_y,
            l.max_scroll_y,
            l.content_extent,
        ] {
            push(&mut b, bits(v));
        }
        put(&mut b, l.list_id.as_bytes());
        assert!(!l.group.as_deref().is_some_and(str::is_empty));
        put(&mut b, l.group.as_deref().unwrap_or("").as_bytes());
        push(&mut b, l.slots.len() as u32);
        for r in &l.slots {
            for v in [
                r.row_node as u32,
                r.logical_index as u32,
                bits(r.y),
                bits(r.height),
            ] {
                push(&mut b, v)
            }
            put(&mut b, r.key.as_bytes());
        }
    }
    push(&mut b, hs.len() as u32);
    for h in hs {
        for v in [h.handle_node, h.row_node, h.list_node] {
            push(&mut b, v as u32)
        }
        b.push(h.disabled as u8);
    }
    b
}
fn roll(r: &mut u64) -> u32 {
    *r ^= *r << 13;
    *r ^= *r >> 7;
    *r ^= *r << 17;
    (*r >> 17) as u32
}
fn sample(r: &mut u64, i: u32, slots: u32) -> Vec<u8> {
    let mut b = vec![];
    let names: &[&[u8]] = &[
        b"",
        "水☃".as_bytes(),
        b"x\0\n",
        b"\x7f",
        "🧑".as_bytes(),
        b"abc",
    ];
    let n = if i < 64 { 1 } else { roll(r) % 3 };
    push(&mut b, n);
    for _ in 0..n {
        for _ in 0..9 {
            push(&mut b, roll(r))
        }
        for _ in 0..2 {
            put(&mut b, names[roll(r) as usize % 6])
        }
        push(&mut b, slots);
        for j in 0..slots {
            push(&mut b, j);
            push(&mut b, roll(r) % 4);
            push(&mut b, roll(r));
            push(&mut b, roll(r));
            put(&mut b, names[roll(r) as usize % 6]);
        }
    }
    let count = roll(r) % 4;
    push(&mut b, count);
    for j in 0..count {
        for _ in 0..3 {
            push(&mut b, roll(r))
        }
        b.push((j + i) as u8);
    }
    let pos = roll(r) as usize % b.len();
    match i % 10 {
        0 => b.truncate(pos),
        1 => b[pos] = roll(r) as u8,
        2 => {
            let at = pos.min(b.len() - 4);
            b[at..at + 4].fill(255)
        }
        3 => b.extend_from_slice(b"trailing"),
        4 if n > 0 => b.splice(40..44, [1, 0, 0, 0, 255]).for_each(drop),
        5 => b[0..4].fill(255),
        _ => (),
    }
    b
}
#[test]
fn ah_generated() {
    let mode = std::env::var("AH_MODE").unwrap();
    let result = std::env::var("AH_RESULTS").unwrap();
    let mut seed = 0x75b3a80712aa355d;
    let original = crate::gestures::decode_reorder_sync;
    if mode == "bench" {
        let wire = sample(&mut seed, 9, 64);
        let mut data = String::new();
        for _ in 0..9 {
            for f in [original as fn(&[u8]) -> Frame, decode_reorder_sync] {
                let t = std::time::Instant::now();
                for _ in 0..5000 {
                    black_box(f(black_box(&wire)));
                }
                data += &format!("{} ", t.elapsed().as_nanos());
            }
            data.push('\n');
        }
        std::fs::write(result, data).unwrap();
        return;
    }
    let mut total = 0;
    let mut accepted = 0;
    for i in 0..if mode == "capture" { 24 } else { 1_000_000 } {
        let size = if i == 80 { 8193 } else { roll(&mut seed) % 7 };
        let b = sample(&mut seed, i, size);
        let want = canonical(&original(&b));
        if i < 24 {
            crate::ah_trace::emit(1, &b, &want);
        }
        let got = canonical(&decode_reorder_sync(&b));
        assert_eq!(got, want, "input {i} {b:?}");
        total += 1;
        accepted += u32::from(!got.is_empty());
    }
    let membership = compare_members(&mut seed, total);
    std::fs::write(
        result,
        format!("reorder {total} {accepted} {}\n{membership}", total - accepted),
    )
    .unwrap();
}
