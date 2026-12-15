use exact_android::entries_delta::{decode_entries_tail, encode_entries_tail, EntryDeltaRow};
use std::hint::black_box;
use std::time::Instant;

mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}

fn step(s: &mut u32) -> u32 {
    *s = s.wrapping_mul(1664525).wrapping_add(1013904223);
    *s
}

fn stress() {
    let mut seed = 0x12120003;
    let mut input = Vec::with_capacity(188);
    let mut out = [0u64; 25];
    let mut encoded = [0u8; 188];
    let mut refused = 0;
    let mut accepted = 0;
    for i in 0..1_000_000 {
        let n = (step(&mut seed) >> 16) % 5;
        input.clear();
        input.extend_from_slice(&0x454e5452u32.to_le_bytes());
        input.extend_from_slice(&n.to_le_bytes());
        for _ in 0..n * 9 {
            input.extend_from_slice(&step(&mut seed).to_le_bytes());
        }
        let noise = step(&mut seed);
        match i % 10 {
            0 => input.truncate((noise as usize) % input.len()),
            1 => input[(noise as usize) % 4] ^= 1,
            2 => input[4..8].copy_from_slice(&noise.to_le_bytes()),
            3 => input.extend_from_slice(&noise.to_le_bytes()),
            4 => input.truncate(input.len() - 1),
            _ => {}
        }
        out.fill(u64::MAX);
        let got = k::ah_entries_delta_decode_entries_tail(&input, &mut out).unwrap();
        let Some(decoded) = decode_entries_tail(&input) else {
            assert_eq!(got, -2, "{i} {input:?}");
            assert!(out.iter().all(|&x| x == u64::MAX), "{i} {input:?}");
            refused += 1;
            continue;
        };
        accepted += 1;
        assert_eq!(got as usize, decoded.len(), "{i} {input:?}");
        for (r, slot) in decoded.iter().zip(out.chunks_exact(5)) {
            assert_eq!(slot[0], r.visit, "{i} {input:?}");
            assert_eq!(slot[1] as u32, r.node_id, "{i} {input:?}");
            assert_eq!((slot[1] >> 32) as u32, r.outlet, "{i} {input:?}");
            assert_eq!(slot[2] as u32, r.col_x.to_bits(), "{i} {input:?}");
            assert_eq!((slot[2] >> 32) as u32, r.col_w.to_bits(), "{i} {input:?}");
            assert_eq!(slot[3] as u32, r.order, "{i} {input:?}");
            assert_eq!((slot[3] >> 32) as u32, r.modal_group, "{i} {input:?}");
            assert_eq!(slot[4] as u8, r.column, "{i} {input:?}");
            assert_eq!((slot[4] >> 8) as u8, r.presentation, "{i} {input:?}");
            assert_eq!(
                slot[4] >> 16,
                u64::from(r.selected)
                    | (u64::from(r.back_guarded) << 1)
                    | (u64::from(r.is_back_top) << 3)
                    | (u64::from(r.is_back_incoming) << 4),
                "{i} {input:?}"
            );
        }
        let mut expected = Vec::new();
        encode_entries_tail(&mut expected, &decoded);
        encoded.fill(77);
        let len = k::ah_entries_delta_encode_entries_tail(&out[..decoded.len() * 5], &mut encoded)
            .unwrap();
        assert_eq!(len as usize, expected.len(), "{i} {input:?}");
        assert_eq!(
            &encoded[..len as usize],
            expected.as_slice(),
            "{i} {input:?}"
        );
        assert_eq!(encoded[len as usize], 77, "{i} {input:?}");
    }
    println!("decode {} {accepted} {refused}", accepted + refused);
}

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Counter;
static BYTES: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static COUNT: Counter = Counter;

fn sample(mode: usize, input: &[u8]) -> (u128, usize, u64) {
    let mut out = [0u64; 20];
    let mut sum = 0;
    let before = BYTES.load(Ordering::Relaxed);
    let start = Instant::now();
    for _ in 0..100_000 {
        let bytes = black_box(input);
        if mode == 2 {
            let count = k::ah_entries_delta_decode_entries_tail(bytes, &mut out).unwrap();
            sum += black_box(out[(count as usize - 1) * 5]);
        } else {
            let rows = if mode == 1 {
                owned::decode_entries_tail(bytes)
            } else {
                decode_entries_tail(bytes)
            };
            sum += black_box(rows.unwrap()).last().unwrap().visit;
        }
    }
    (
        start.elapsed().as_nanos(),
        BYTES.load(Ordering::Relaxed) - before,
        sum,
    )
}
fn bench() {
    let r = EntryDeltaRow {
        visit: 3,
        node_id: 2,
        outlet: 1,
        col_x: 12.0,
        col_w: 200.0,
        order: 1,
        modal_group: 0,
        column: 1,
        presentation: 0,
        selected: true,
        back_guarded: false,
        is_back_top: false,
        is_back_incoming: false,
    };
    let mut input = Vec::new();
    encode_entries_tail(&mut input, &[r; 4]);
    assert_eq!(
        decode_entries_tail(&input),
        owned::decode_entries_tail(&input)
    );
    for pair in 0..=9 {
        let mut results = [(0, 0, 0); 4];
        for i in 0..4 {
            let mode = if pair % 2 == 0 { i } else { 3 - i };
            results[mode] = sample(mode, &input);
        }
        let [rust, adapter, raw, repeat] = results;
        assert!(results.iter().all(|r| r.2 == 300000));
        if pair != 0 {
            println!(
                "decode4\t100000\t{pair}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                rust.0, adapter.0, raw.0, repeat.0, rust.1, adapter.1, raw.1, repeat.1, rust.2
            );
        }
    }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        bench()
    } else {
        stress();
        transitions()
    }
}

fn transitions() {
    use exact_android::entries_delta::{mark_back_incoming, predictive_back_enabled};
    let mut seed = 0x12120004;
    let mut incoming = 0;
    let mut enabled = 0;
    let mut stack = Vec::new();
    let mut popped = Vec::new();
    let mut scene = [0; 80];
    let mut before = [0; 16];
    let mut after = [0; 16];
    let mut parts = [0; 16];
    let mut effects = [0; 16];
    let mut cases = 0;
    for i in 0..100_000 {
        let n = 1 + (step(&mut seed) >> 28) as usize;
        let mut pick = |limit| (step(&mut seed) >> 8) % limit;
        let tabbed = pick(2) != 0;
        let hidden = ColumnRect {
            column: pick(10) as u8,
            visible: false,
            width_px: 0,
            x_px: 0,
        };
        popped.clear();
        stack.clear();
        for j in 0..n {
            let top = j + 1 == n;
            let mut visit = u64::from(pick(24));
            if !top && pick(8) == 0 {
                visit |= 1 << 63;
            }
            if top || pick(6) == 0 {
                popped.push(visit);
            }
            stack.push(EntryDeltaRow {
                visit,
                node_id: pick(16),
                outlet: pick(4),
                col_x: pick(2000) as f32,
                col_w: [0.0, -0.0, 40.0, f32::NAN][pick(4) as usize],
                order: pick(12),
                modal_group: if pick(4) == 0 { 1 + pick(3) } else { 0 },
                column: pick(10) as u8,
                presentation: pick(5) as u8,
                selected: top || pick(3) != 0,
                back_guarded: pick(8) == 0,
                is_back_top: top || pick(64) == 0,
                is_back_incoming: pick(2) != 0,
            });
        }
        let mut buf = words(&stack);
        let back = predictive_back_enabled(&stack);
        assert_eq!(
            k::ah_entries_delta_predictive_back_enabled(&buf).unwrap(),
            back,
            "{i}"
        );
        enabled += u32::from(back);
        mark_back_incoming(&mut stack, &popped, &[hidden], tabbed);
        let result = k::ah_entries_delta_mark_back_incoming(
            &mut buf,
            &popped,
            &columns(&[hidden]),
            true,
            tabbed,
            &mut scene,
            &mut before,
            &mut after,
            &mut parts,
            &mut effects,
        )
        .unwrap();
        assert_eq!(result, 0, "{i}");
        assert_eq!(buf, words(&stack), "{i} {stack:?} {popped:?} {tabbed}");
        incoming += usize::from(stack.iter().any(|r| r.is_back_incoming));
        cases += 1;
    }
    println!("transitions {cases} {enabled} {incoming}");
}
