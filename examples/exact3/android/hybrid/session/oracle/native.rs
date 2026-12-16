use crate::{session_loan, FixedMeasure, SafeAreaInsets, Session, Target, Viewport};
use std::hint::black_box;
mod k {
    include!(concat!(env!("AH_ABI"), "/hybrid.rs"));
}
#[test]
fn ah_generated() {
    let path = std::env::var("AH_RESULTS").unwrap();
    crate::ah_trace::emit(
        33,
        &[],
        &[
            crate::BODY_CEILING as u32,
            crate::MAX_SCENE_DEPTH as u32,
            crate::NODE_WIRE_FLAGS_MASK as u32,
            crate::FLAG_AX_SELECTED as u32,
            crate::FLAG_AX_CHECKED as u32,
            crate::FLAG_AX_PRESSED as u32,
            crate::FLAG_AX_EXPANDED as u32,
            crate::FLAG_AX_HIDDEN as u32,
            crate::FLAG_COVERED as u32,
            crate::FLAG_DIALOG_ROOT as u32,
            crate::FLAG_AX_LIVE_POLITE as u32,
            crate::FLAG_AX_LIVE_ASSERTIVE as u32,
            crate::FLAG_AX_LIVE_OFF as u32,
            crate::FLAG_AX_INVALID as u32,
            crate::FLAG_AX_VALUED as u32,
            crate::FLAG_AX_COLLAPSED as u32,
            crate::AX_VALUE_TAIL_MAGIC as u32,
            crate::AX_VALUE_MAX as u32,
        ]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect::<Vec<_>>(),
    );
    let plan=contract::compile("component App\n  state count = 0\n  action inc\n    count = count + 1\n  view\n    column\n      text \"Count\"\n      button press=inc\n        text \"Increment\"\n").unwrap().encode();
    let mut session = Session::boot(
        &plan,
        123,
        Viewport {
            width: 390.,
            height: 844.,
            font: 16.,
        },
        SafeAreaInsets::default(),
        FixedMeasure,
    )
    .unwrap();
    session.take_and_acknowledge_delta().unwrap();
    let s = session.snapshot();
    let ids = s.all_reading_order();
    assert!(!ids.is_empty());
    let mut seed = 0x9aac52feu32;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    if std::env::var("AH_MODE").unwrap() == "bench" {
        let id = *ids.iter().find(|&&id| s.takes_input(id)).unwrap();
        let g = s.item(id).unwrap().node.generation;
        let r = s.header.revision;
        let t = Target::new(r, id, g);
        let (a, b) = session_loan::owner(s, r, id, g, false);
        let mut out = String::new();
        for i in 0..10 {
            for j in 0..3 {
                let arm = ["rust", "abi", "adapter"][(i + j) % 3];
                let start = std::time::Instant::now();
                let mut hits = 0;
                for _ in 0..200000 {
                    let ok = if arm == "rust" {
                        s.accepts_target(black_box(&t))
                    } else if arm == "adapter" {
                        let (rows, meta) = session_loan::owner(black_box(s), r, id, g, false);
                        k::ah_session_target(&rows, &meta).unwrap()
                    } else {
                        k::ah_session_target(black_box(&a), black_box(&b)).unwrap()
                    };
                    hits += ok as u32;
                }
                let ns = start.elapsed().as_nanos();
                assert_eq!(hits, 200000);
                if i != 0 {
                    out += &format!("{i} {} {ns} {hits}\n", arm);
                }
            }
        }
        std::fs::write(path, out).unwrap();
        return;
    }
    let mut counts = [0u32; 2];
    for i in 0..1000000 {
        let mut id = ids[random() as usize % ids.len()];
        let mut g = s.item(id).unwrap().node.generation;
        let mut r = s.header.revision;
        match random() % 10 {
            0 => id = random(),
            1 => g ^= 1,
            2 => r += 1,
            3 => r = 0,
            4 => r = u64::MAX,
            _ => {}
        }
        let submit = random() & 3 == 0;
        let expected =
            s.accepts_target(&Target::new(r, id, g)) && (!submit || s.field_accepts_submit(id));
        let (a, b) = session_loan::owner(s, r, id, g, submit);
        let got = k::ah_session_target(&a, &b).unwrap();
        assert_eq!(got, expected, "{i} {a:?} {b:?}");
        counts[got as usize] += 1;
    }
    assert!(counts[0] > 0 && counts[1] > 0);
    std::fs::write(
        path,
        format!(
            "target {} {} {}\n",
            counts[0] + counts[1],
            counts[0],
            counts[1]
        ),
    )
    .unwrap();
}
