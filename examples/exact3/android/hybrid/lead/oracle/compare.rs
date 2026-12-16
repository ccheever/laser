use exact_android::fields;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

mod traits {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}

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

const N: u32 = 1_000_000;

#[inline(never)]
fn rust(x: u32) -> u32 {
    fields::pack_traits(
        x,
        x >> 3,
        x >> 6,
        x >> 9,
        x & 1 != 0,
        x & 2 != 0,
        x & 4 != 0,
        x & 8 != 0,
    )
}

#[inline(never)]
fn laser(x: u32) -> u32 {
    traits::ah_fields_pack_traits(
        x,
        x >> 3,
        x >> 6,
        x >> 9,
        x & 1 != 0,
        x & 2 != 0,
        x & 4 != 0,
        x & 8 != 0,
    )
    .unwrap()
}

fn timed(f: fn(u32) -> u32) -> (u128, usize, u64) {
    let mut total = 0u64;
    let before = BYTES.load(Ordering::Relaxed);
    let start = Instant::now();
    for i in 0..N {
        total += u64::from(f(black_box(i.wrapping_mul(2654435761))));
    }
    (
        start.elapsed().as_nanos(),
        BYTES.load(Ordering::Relaxed) - before,
        total,
    )
}

fn bench() {
    for pair in 0..=9 {
        let (r, k) = if pair % 2 == 0 {
            (timed(rust), timed(laser))
        } else {
            let k = timed(laser);
            (timed(rust), k)
        };
        assert_eq!(r.2, k.2);
        if pair != 0 {
            println!(
                "pack\t{N}\t{pair}\t{}\t{}\t{}\t{}\t{}",
                r.0, k.0, r.1, k.1, k.2
            );
        }
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        bench()
    } else {
        check_utf16();
        check_edits();
        check_traits();
        check_hints();
    }
}

fn random(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}

fn check_utf16() {
    let mut seed = 0x1246_1246;
    let mut rejected = 0;
    for i in 0..N {
        let mut units = Vec::new();
        for _ in 0..(i % 16) {
            let r = random(&mut seed);
            let u = (r >> 16) as u16;
            match (r >> 8) % 12 {
                0 => units.extend([0xd800 | (u & 1023), 0xdc00 | (r as u16 & 1023)]),
                1 => units.push(0xd800 | (u & 2047)),
                2 => units.push([0, 10, 13, 127, 128, 2047, 2048, 65535][u as usize % 8]),
                _ => units.push(u),
            }
        }
        let bytes: Vec<_> = units.iter().flat_map(|u| u.to_le_bytes()).collect();
        let expected = fields::decode_utf16_strict(&units);
        let final_window = i % 2 == 0;
        let end = traits::ah_fields_utf16_window(&bytes, final_window).unwrap();
        let skip = !final_window && matches!(units.last(), Some(0xd800..=0xdbff));
        assert_eq!(
            end as usize,
            bytes.len() - 2 * usize::from(skip),
            "{i} {units:?}"
        );
        let mut dst = vec![0x5a; units.len() * 3 + 1];
        let count = traits::ah_fields_decode_utf16_strict(&bytes, &mut dst).unwrap();
        if let Some(value) = expected {
            assert_eq!(count, value.len() as i64, "{i} {units:?}");
            assert_eq!(&dst[..value.len()], value.as_bytes(), "{i} {units:?}");
            assert_eq!(dst[value.len()], 0x5a, "{i} {units:?}");
        } else {
            assert_eq!(count, -2, "{i} {units:?}");
            assert!(dst.iter().all(|&b| b == 0x5a), "{i} {units:?}");
            rejected += 1;
        }
    }
    println!("utf16 {N} {rejected}");
}

fn check_edits() {
    // Keep K's four buffers and header live throughout each trace. Reset only
    // at a field boundary. Vary composition outside callbacks as the IME does.
    let mut live = [0; 128];
    let mut sent = [0; 128];
    let mut applied = [0; 128];
    let mut held = [0; 128];
    let mut state = [0; 8];
    let mut s = fields::FieldReconcileState::default();
    let mut seed = 0xa51c_1246;
    let mut published = 0;
    for i in 0..N {
        if i % 64 == 0 {
            s = Default::default();
            state = [0; 8];
        }
        let x = random(&mut seed);
        let op = 1 + (x >> 30);
        let queued = (x & 32) != 0;
        if x & 7 == 0 {
            s.composing = true;
            state[6] = 1;
        }
        let mut input = String::new();
        if op <= 2 {
            for _ in 0..((x >> 16) % 12) {
                let r = random(&mut seed);
                input.push(
                    [
                        '\0',
                        '\u{7f}',
                        '\u{80}',
                        'é',
                        '\n',
                        '🪴',
                        '\u{10ffff}',
                        '日',
                        'x',
                    ][(r % 9) as usize],
                );
            }
        }
        let source = [
            s.live_text.clone(),
            s.last_dispatched_text.clone(),
            s.last_applied_engine_text.clone(),
            s.pending_engine_text.clone().unwrap_or_default(),
            input.clone(),
        ];
        let different = traits::ah_fields_differences(
            0,
            input.as_bytes(),
            source[1].as_bytes(),
            source[2].as_bytes(),
            source[3].as_bytes(),
        )
        .unwrap();
        let mut selected = state;
        let decision = traits::ah_fields_dispatch(
            &mut selected,
            op,
            different,
            queued,
            usize::MAX as u64,
            true,
        )
        .unwrap();
        let expected = match op {
            1 => s.on_user_type(&input),
            2 => s.on_engine_text(&input),
            3 => s.on_post_complete(queued),
            _ => s.on_composition_ended(),
        };
        let got = traits::ah_fields_reconcile(
            &mut state,
            op,
            input.as_bytes(),
            queued,
            &mut live,
            &mut sent,
            &mut applied,
            &mut held,
        )
        .unwrap();
        assert_eq!(got, expected as i32, "{i} {op} {input:?}");
        assert_eq!(decision, expected as i32, "{i} {op} {input:?}");
        assert_eq!(selected[4..], state[4..], "{i} {op} {input:?}");
        published += u32::from(expected);
        let want = [
            s.live_text.as_str(),
            s.last_dispatched_text.as_str(),
            s.last_applied_engine_text.as_str(),
            s.pending_engine_text.as_deref().unwrap_or(""),
        ];
        for (j, buf) in [&live, &sent, &applied, &held].into_iter().enumerate() {
            assert_eq!(state[j], want[j].len() as u64, "{i} {op} {input:?}");
            if j < 3 || state[4] != 0 {
                assert_eq!(source[selected[j] as usize], want[j], "{i} {op} {input:?}");
            }
            assert_eq!(
                &buf[..want[j].len()],
                want[j].as_bytes(),
                "{i} {op} {input:?}"
            );
        }
        assert_eq!(
            state[4..],
            [
                s.pending_engine_text.is_some() as u64,
                s.pending_text_posts as u64,
                s.composing as u64,
                s.engine_edit_queued as u64
            ],
            "{i} {op} {input:?}"
        );
    }
    println!("reconcile {N} {published}");
}

fn check_traits() {
    let mut seed = 0x9efd1246;
    for i in 0..N {
        let w = random(&mut seed);
        let color = random(&mut seed);
        let mut words = [0; 9];
        assert!(traits::ah_fields_unpack_traits(w, color, &mut words).unwrap());
        let h = fields::unpack_traits(w, color);
        assert_eq!(
            words,
            [
                h.capitalization,
                h.keyboard,
                h.returnkey,
                h.content,
                h.correction_off as u32,
                h.spelling_off as u32,
                h.secure as u32,
                h.placeholder_coloured as u32,
                h.placeholder_color
            ],
            "{i} {w}"
        );
        assert_eq!(rust(w), laser(w), "{i} {w}");
    }
    println!("traits {N} 0");
}

// A wide snapshot with gaps exercises successful and missing probes at
// multiple depths. Keep the same table and destination across calls.
fn check_hints() {
    use exact_scene::{FieldHints, Item, Kind, Node, Producer, Tables};
    let mut tables = Tables::default();
    let mut seed = 0x1246_5000;
    for i in 0..257 {
        let node = 2 * i + 1;
        tables.roots.push(node);
        tables.items.push(Item {
            node: Node {
                node,
                generation: 1,
                kind: Kind::Box as u32,
                width: 320.0,
                height: 44.0,
                ..Default::default()
            },
            children: Vec::new(),
        });
        let f = random(&mut seed);
        let h = FieldHints {
            node,
            capitalization: f & 3,
            keyboard: (f >> 2) & 7,
            returnkey: (f >> 5) % 6,
            content: (f >> 8) % 39,
            correction_off: (f >> 14) & 1,
            spelling_off: (f >> 15) & 1,
            secure: (f >> 16) & 1,
            coloured: (f >> 17) & 1,
            light: random(&mut seed),
            dark: random(&mut seed),
            ..Default::default()
        };
        tables.sides.fields.insert(node.into(), (h, String::new()));
    }
    let mut producer = Producer::new(1, 1).unwrap();
    producer.walked(tables).unwrap().unwrap();
    let snapshot = producer.snapshot();
    let mut rows = Vec::new();
    for (h, _) in snapshot.rows::<FieldHints>().values() {
        rows.extend([
            h.node,
            h.capitalization,
            h.keyboard,
            h.returnkey,
            h.content,
            h.correction_off,
            h.spelling_off,
            h.secure,
            h.coloured,
            h.light,
            h.dark,
        ]);
    }
    assert_eq!(rows.len(), 257 * 11);
    let mut present = 0;
    let mut want = Vec::with_capacity(9);
    for i in 0..N {
        let x = random(&mut seed);
        let node = (x >> 12) % 520;
        let dark = x & 256 != 0;
        let drop = x & 0x70000 == 0;
        let dynamic = (x & 512 != 0).then_some(random(&mut seed));
        want.clear();
        fields::encode_field_hints(&mut want, snapshot, node, dark, drop, dynamic);
        let mut got = [90; 10];
        let count = traits::ah_fields_encode_field_hints(
            &rows,
            node,
            true,
            dark,
            drop,
            dynamic.is_some(),
            dynamic.unwrap_or_default(),
            &mut got,
        )
        .unwrap();
        assert_eq!(count as usize, want.len(), "{i} node {node}");
        assert_eq!(&got[..want.len()], want.as_slice(), "{i} node {node}");
        assert_eq!(got[want.len()], 90);
        present += u32::from(want[0]);
    }
    assert!(present > 0 && present < N);
    println!("hints {N} {present}");
}
