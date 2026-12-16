include!("inputs.rs");
mod k {
    include!(env!("K_ABI"));
}
#[path = "adapter/lib.rs"]
mod port;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
static K_CALLS: AtomicUsize = AtomicUsize::new(0);

fn probe_runs() {
    let style = ResolvedStyle::initial();
    let large = ResolvedStyle {
        font_size: 53.0,
        ..style
    };
    let text = "a".repeat(65535) + "🌐";
    let runs = [
        TextRun::new("", style),
        TextRun::new(&text, large),
        TextRun::new("San ", style),
        TextRun::new("José\n", large),
    ];
    for width in [
        AxisOffer::Definite(39.0),
        AxisOffer::MinContent,
        AxisOffer::MaxContent,
    ] {
        let r = Measurement {
            runs: &runs,
            paragraph: Paragraph::initial(style),
            width,
            height: AxisOffer::MaxContent,
            exclusions: &[],
            atoms: MarkupAtoms {
                kinds: "",
                faces: "",
            },
        };
        let expected = caltrain::MonospacePlatform.measure(&r);
        let before = K_CALLS.load(Relaxed);
        assert_eq!(port::MonospacePlatform.measure(&r), expected);
        assert_eq!(
            K_CALLS.load(Relaxed),
            before + 5,
            "missing K call: cal_chunk"
        );
    }
}

fn check_input(
    i: usize,
    bytes: &[u8],
    size: f32,
    width: f32,
    tag: u32,
    has: bool,
    substitute: bool,
) -> bool {
    let offer = [
        AxisOffer::Definite(width),
        AxisOffer::MinContent,
        AxisOffer::MaxContent,
    ][tag as usize];
    let mut result = [0; 3];
    let ok = k::cal_measure(
        bytes,
        tag,
        width.to_bits(),
        size.to_bits(),
        has,
        &mut result,
    )
    .unwrap();
    let text = std::str::from_utf8(bytes);
    assert_eq!(ok, text.is_ok(), "input {i}: {bytes:?}");
    if let Ok(s) = text {
        let m = measure(s, size, offer, has, |r| {
            caltrain::MonospacePlatform.measure(r)
        });
        // Start the observation after both the raw K comparison and
        // Rust's result. Only the adapter call can advance it.
        let before = K_CALLS.load(Relaxed);
        let v = measure(s, size, offer, has, |r| {
            if substitute && tag == 1 {
                caltrain::MonospacePlatform.measure(r)
            } else {
                port::MonospacePlatform.measure(r)
            }
        });
        for words in [
            result,
            [v.width.to_bits(), v.height.to_bits(), v.baseline.to_bits()],
        ] {
            for (got, want) in words.into_iter().zip([m.width, m.height, m.baseline]) {
                assert!(
                    got == want.to_bits() || want.is_nan() && f32::from_bits(got).is_nan(),
                    "input {i}: {s:?} {tag} {width:?} {size:?} {got:x} != {:x}",
                    want.to_bits()
                );
            }
        }
        assert_eq!(
            K_CALLS.load(Relaxed),
            before + if i == 0 { 3 } else { 1 },
            "missing K call: cal_measure input {i} offer {tag}"
        );
    }
    let mut state = [0; 3];
    let mut continued = [0; 3];
    assert_eq!(
        k::cal_chunk(
            bytes,
            tag,
            width.to_bits(),
            size.to_bits(),
            has,
            &mut state,
            &mut continued
        )
        .unwrap(),
        ok,
        "chunk input {i}: {bytes:?} offer {tag} {width:?} {size:?}"
    );
    if ok {
        for (got, want) in continued.into_iter().zip(result) {
            assert!(
                got == want || f32::from_bits(got).is_nan() && f32::from_bits(want).is_nan(),
                "chunk input {i}: {bytes:?} offer {tag} {width:?} {size:?} {got:x} != {want:x}"
            );
        }
    } else {
        assert_eq!(state, [0; 3]);
        assert_eq!(continued, [0; 3]);
    }
    ok
}

fn main() {
    let substitute = std::env::args().nth(1).as_deref() == Some("--substitute-rust");
    let mut seed = 1902u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed
    };
    let mut counts = [0u32; 2];
    for i in 0..1_000_000 {
        let mut bytes = Vec::new();
        for _ in 0..next() % 12 {
            match next() % 9 {
                0 => bytes.push((i % 256) as u8),
                1 => bytes.push(b'\n'),
                2 => bytes.extend_from_slice("🌐".as_bytes()),
                3 => bytes.extend_from_slice("é\r\n".as_bytes()),
                _ => bytes.push((next() >> 25) as u8),
            }
        }
        if i == 0 {
            bytes = vec![b'Z'; 131073];
        }
        let size = f32::from_bits(next());
        let width = f32::from_bits(next());
        let tag = next() % 3;
        let has = next() % 16 != 0 || i == 0;
        if !has {
            bytes.clear()
        }
        let ok = check_input(i, &bytes, size, width, tag, has, substitute);
        counts[ok as usize] += 1;
    }
    // Random bit patterns rarely hit an exact infinity or signed zero.
    // Force both input words independently with an actual first run.
    let values = [
        -0.0_f32,
        0.0,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NAN,
        f32::from_bits(1),
        -f32::from_bits(1),
        16.0,
    ];
    let mut edges = 0;
    for size in values {
        for width in values {
            for text in ["", "xy\n🌐", "a", "\n"] {
                assert!(check_input(
                    1_000_000 + edges,
                    text.as_bytes(),
                    size,
                    width,
                    0,
                    true,
                    substitute
                ));
                edges += 1;
            }
        }
    }
    println!("float_measure {edges}");
    probe_runs();
    println!("chunk {} {}", counts[0], counts[1]);
    println!("measure {} {}", counts[0], counts[1]);
}
