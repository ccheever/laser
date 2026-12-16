use std::panic::catch_unwind;
use std::sync::atomic::{AtomicUsize, Ordering};
mod k {
    include!("abi/navigation.rs");
}
mod swift;
mod reference {
    include!(concat!(
        env!("RUST_TREE"),
        "/apple/tool/tests/navigation/applier_helpers.rs"
    ));
}
include!("reference.inc");

static CALLS: [AtomicUsize; 3] = [const { AtomicUsize::new(0) }; 3];
const SEED: u64 = 0x3be19417;
struct Random(u64);
impl Random {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        u32::try_from(self.0 >> 32).unwrap()
    }
}

fn outcome(f: impl FnOnce() -> String + std::panic::UnwindSafe) -> Result<String, String> {
    catch_unwind(f).map_err(|err| match err.downcast::<String>() {
        Ok(s) => *s,
        Err(other) => other.downcast_ref::<&str>().unwrap().to_string(),
    })
}

fn packed(c: [u8; 3]) -> u32 {
    u32::from_le_bytes([c[0], c[1], c[2], 0])
}

fn byte_edges() -> usize {
    let mut n = 0;
    for tag in 0..=u8::MAX {
        let bytes = [tag];
        let valid = std::str::from_utf8(&bytes).is_ok();
        let mut dst = [0xa5; 128];
        let expected = if valid { -1 } else { -3 };
        for answer in [
            k::at_navigation_animation(&bytes, &mut dst).unwrap(),
            k::at_navigation_departing(&bytes, &mut dst).unwrap(),
            k::at_navigation_scene(&bytes, &mut dst).unwrap(),
            k::at_navigation_attributes(&bytes, b"zz", b"value", &mut dst).unwrap(),
        ] {
            assert_eq!(answer, expected, "byte {tag}");
            assert_eq!(dst, [0xa5; 128], "unexpected write on byte {tag}");
            n += 1;
        }
        let launch =
            k::at_navigation_launch(0, &bytes, b"p", b"", b"", b"", b"", &mut dst).unwrap();
        assert_eq!(launch == u32::MAX, !valid || tag == 0, "device byte {tag}");
        n += 1;
    }
    n
}

fn float_edges() -> usize {
    let mut n = 0;
    for width in [0., -0., 1., f64::MAX, f64::INFINITY, f64::NAN] {
        for height in [0., -0., -1., f64::NEG_INFINITY, f64::NAN] {
            let expected = points(width, height, -0., 30.);
            let mut output = [0.; 14];
            assert!(k::at_navigation_margins(width, height, -0., 30., &mut output).unwrap());
            for (&a, &b) in output.iter().zip(expected.iter().flatten()) {
                if !(a.is_nan() && b.is_nan()) {
                    assert_eq!(a.to_bits(), b.to_bits(), "frame {width} {height}");
                }
            }
            n += 1;
        }
    }
    n
}

fn main() {
    use reference::*;
    let tags = byte_edges();
    let floats = float_edges();
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |error| {
        if !error.location().map_or(false, |loc| {
            loc.file().ends_with("applier_helpers.rs") || loc.file().ends_with("swift.rs")
        }) {
            hook(error);
        }
    }));
    let mut rng = Random(SEED);
    let mut counts = [0u64; 7];
    let mut refused = [0u64; 7];
    let helpers = [
        (
            extract_applier_animation_helpers as fn(&str) -> String,
            "#if NAVIGATION || ALERTS\n",
            "\n#endif\nfinal class SessionView:",
        ),
        (
            extract_applier_departing_methods,
            "    func clearDepartingLayers() {",
            "\n  #else\n    @inline(__always) func clearDepartingLayers()",
        ),
        (
            extract_scene_content,
            "  final class SceneContent: UIView {",
            "\n#endif",
        ),
    ];
    // Returning the original answer must fail the same call-count check.
    let bypass = std::env::args().nth(1).map(|s| s.parse::<usize>().unwrap());
    let mut scratch = Vec::new();
    let mut input = String::new();
    let mut pixels = vec![0u8; 8 * 8 * 4];
    let mut tag = 0u8;
    let limit = if bypass.is_some() { 1 } else { 1_000_000 };
    for i in 0..limit {
        let word = rng.next();
        let pad = match i % 31 {
            0 => String::new(),
            1 => "λ🌲\r\n\t".into(),
            2 => "#if X\n#if Y\n#endif\n#endif".into(),
            3 => "\0".into(),
            4 if i < 5 => "a".repeat(65536),
            _ => format!(
                "{word:x}{}{}",
                char::from(tag),
                "}".repeat(usize::try_from(word % 17).unwrap())
            ),
        };
        for (index, &(original, start, end)) in helpers.iter().enumerate() {
            input.clear();
            input.push_str(&pad);
            match i % 64 {
                0 => input.push_str(end),
                1 => input.push_str(start),
                2 => {
                    input.push_str(end);
                    input.push_str(start);
                    input.push_str(end);
                }
                3 => {
                    input.push_str(start);
                    input.push_str(start);
                    input.push_str(end);
                    input.push_str(end);
                }
                _ => {
                    input.push_str(start);
                    input.push_str(&pad);
                    input.push_str(end);
                    input.push_str(&pad);
                }
            }
            let expected = outcome(|| original(&input));
            let before = CALLS[index].load(Ordering::Relaxed);
            let actual = outcome(|| {
                if bypass == Some(index) {
                    original(&input)
                } else {
                    swift::extract(index, &input)
                }
            });
            if CALLS[index].load(Ordering::Relaxed) != before + 1 {
                eprintln!("skipped K helper {index}");
                std::process::exit(42);
            }
            if actual != expected {
                eprintln!("helper {index} input {input:?} expected {expected:?} got {actual:?}");
                std::process::exit(1);
            }
            counts[index] += 1;
            refused[index] += u64::from(expected.is_err());
        }
        let anchor =
            ["", "λ", "aa", "\n", "a", "🌲", "\0", "#if X"][usize::try_from(word % 8).unwrap()];
        let value = if i % 7 == 0 { "" } else { pad.as_str() };
        let src = match i % 5 {
            0 => pad.clone(),
            1 => format!("{anchor}{pad}{anchor}"),
            2 => "aaa".into(),
            3 => format!("{pad}{anchor}"),
            _ => format!("{anchor}{pad}"),
        };
        let answer = fixture_attributes(&src, anchor, value);
        let n = src.len() + 1 + value.len();
        scratch.resize(n, 0);
        let written = k::at_navigation_attributes(
            src.as_bytes(),
            anchor.as_bytes(),
            value.as_bytes(),
            &mut scratch,
        )
        .unwrap();
        let ok = match &answer {
            None => written == -1,
            Some(s) => usize::try_from(written) == Ok(s.len()) && s.as_bytes() == scratch,
        };
        if !ok {
            eprintln!("attributes {src:?} {anchor:?} {value:?} expected {answer:?} got {written} {scratch:?}");
            std::process::exit(1);
        }
        counts[3] += 1;
        refused[3] += u64::from(answer.is_none());

        let kind = word % 3;
        let clean = pad.replace('\0', "");
        let dev = Device {
            id: format!("sim-{word}"),
        };
        let product = Bundle {
            identifier: format!("app.{i}"),
        };
        let tree = format!("{word}.json");
        let seed = format!("{word}");
        let extra = if kind == 2 {
            vec![]
        } else {
            vec!["--extra", clean.as_str(), ""]
        };
        let args = match kind {
            0 => strings(&extra),
            1 => walk_arguments(&tree, &clean, &seed, &extra),
            _ => resident_arguments(&clean, &seed),
        };
        let launch = dev.arguments(
            &product,
            &args.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        let wanted = launch.join("\0") + "\0";
        let mut tail = extra.join("\0").into_bytes();
        if !extra.is_empty() {
            tail.push(0);
        }
        let bad = i % 19 == 0;
        scratch.resize(wanted.len() - usize::from(bad), 0);
        let len = k::at_navigation_launch(
            kind,
            dev.id.as_bytes(),
            product.identifier.as_bytes(),
            tree.as_bytes(),
            clean.as_bytes(),
            seed.as_bytes(),
            &tail,
            &mut scratch,
        )
        .unwrap();
        if !(if bad {
            len == u32::MAX
        } else {
            usize::try_from(len) == Ok(wanted.len()) && scratch == wanted.as_bytes()
        }) {
            eprintln!(
                "launch {kind} {launch:?} capacity {} got {len} {scratch:?}",
                scratch.len()
            );
            std::process::exit(1);
        }
        counts[4] += 1;
        refused[4] += u64::from(bad);

        let [a, b, c, d] = word.to_le_bytes().map(usize::from);
        let (width, height, channels) = (1 + a % 8, 1 + b % 8, 3 + c % 2);
        let (x, y) = (c % width, d % height);
        let (x1, y1) = ((a / 8) % (width + 1), (b / 8) % (height + 1));
        pixels.resize(width * height * channels, 0);
        for chunk in pixels.chunks_mut(4) {
            chunk.copy_from_slice(&rng.next().to_le_bytes()[..chunk.len()]);
        }
        let image = Screenshot {
            pixels,
            width,
            height,
            channels,
        };
        let shown = i % 2 == 0;
        let (bg, num) = ink(&image, [x, y, x1, y1], shown);
        let short = i % 67 == 0;
        let data = &image.pixels[..image.pixels.len() - usize::from(short)];
        let [w, h, ch, px, py, right, bottom] =
            [width, height, channels, x, y, x1, y1].map(|n| u32::try_from(n).unwrap());
        let pixel = k::at_navigation_pixel(data, w, h, ch, px, py).unwrap();
        let label = k::at_navigation_label(data, w, h, ch, px, py, right, bottom, shown).unwrap();
        let expected = if short {
            (u32::MAX, u64::MAX)
        } else {
            (
                packed(image.pixel(x, y)),
                u64::from(packed(bg)) | (u64::from(num) << 32),
            )
        };
        if (pixel, label) != expected {
            eprintln!("image {w} {h} {ch} {px} {py} {right} {bottom} {shown} {data:?} expected {expected:?} got {pixel} {label}");
            std::process::exit(1);
        }
        for index in [5, 6] {
            counts[index] += 1;
            refused[index] += u64::from(short);
        }
        pixels = image.pixels;
        tag = tag.wrapping_add(1);
    }
    let names = [
        "animation",
        "departing",
        "scene",
        "attributes",
        "launch",
        "pixel",
        "label",
    ];
    let json = |values: [u64; 7]| {
        names
            .iter()
            .zip(values)
            .map(|(n, v)| format!("\"{n}\":{v}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    println!(
        "{{\"byte_edges\":{tags},\"float_edges\":{floats},\"seed\":{SEED},\"cases\":{{{}}},\"refusals\":{{{}}}}}",
        json(counts),
        json(refused)
    );
}
