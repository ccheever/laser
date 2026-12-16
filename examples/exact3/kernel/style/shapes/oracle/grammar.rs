use exact_kernel_style::{
    clip::ClipPath,
    corner::{Corner, CornerShape},
    ShapeOutside,
};
use laser_style as k;
struct Rand(u64);
impl Rand {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as usize
    }
    fn pick<'a>(&mut self, a: &[&'a str]) -> &'a str {
        a[self.next() % a.len()]
    }
    fn mutate(&mut self, i: usize, s: &mut String) {
        match i % 17 {
            0 => s.insert(0, (i as u8) as char),
            1 => s.push((i as u8) as char),
            2 => {
                let at = self.next() % (s.len() + 1);
                if s.is_char_boundary(at) {
                    s.truncate(at)
                }
            }
            3 => {
                let at = self.next() % (s.len() + 1);
                if s.is_char_boundary(at) {
                    s.insert(at, (i % 32) as u8 as char)
                }
            }
            4 => s.make_ascii_uppercase(),
            5 => *s = format!("\u{2000}\r\n{s}\t\u{a0}"),
            _ => {}
        }
    }
}
fn css(f: impl Fn(&mut [u8]) -> i64) -> String {
    let mut b = [0; 256];
    let n = f(&mut b);
    if n < -1 {
        let mut v = vec![0; usize::try_from(-2 - n).unwrap()];
        assert_eq!(f(&mut v), i64::try_from(v.len()).unwrap());
        String::from_utf8(v).unwrap()
    } else {
        String::from_utf8(b[..usize::try_from(n).unwrap()].to_vec()).unwrap()
    }
}
fn main() {
    for x in [0f32, -0.] {
        for y in [0f32, -0.] {
            let width = std::hint::black_box(x);
            let height = std::hint::black_box(y);
            let expected = exact_kernel_style::corner::apple_radius_limit(width, height);
            let actual = k::ks_corner_apple_radius_limit(
                width.to_bits(),
                height.to_bits(),
                cfg!(target_arch = "aarch64"),
            )
            .unwrap();
            assert_eq!(actual, expected.to_bits(), "zero tie {x:?} {y:?}");
        }
    }
    let state = k::ks_clip_register(k::ks_corner_register(k::KsGrammar::default()).unwrap()).unwrap();
    assert_eq!(state.flags, 18);
    for css in ["inset(5px round closest-side)", "inset(1px round farthest-side)"] {
        assert!(ShapeOutside::parse(css).is_none());
        assert_eq!(k::ks_shape_outside_parse(css.as_bytes(), &mut [0; 130]).unwrap(), 0);
    }
    let mut g = Rand(0xd2026121515);
    let mut shape = [0; 130];
    let mut rows = [0; 512];
    let mut commands = [0; 512];
    let mut counts = [0u64; 3];
    let mut attempts = 0u64;
    for i in 0..1_000_000 {
        attempts += 1;
        let mut n = g
            .pick(&[
                "",
                "-0",
                "+1.",
                ".5",
                "1E+3",
                "-1e-4",
                "3.4028235e38",
                "1e309",
                "NaN",
                "+inf",
                "infinity",
                "0",
                "1",
                "-infinity",
                "Infinity",
                "-Infinity",
                "-Inf",
                "-3.1",
                "2e",
                "1e-45",
            ])
            .to_owned();
        if i % 7 == 0 {
            n = format!("{}.{}e{}", g.next() % 400, g.next() % 1000, g.next() % 50)
        }
        if i % 32768 == 1 {
            n = "0".repeat(4096)
        }
        let sp = g.pick(&[
            " ", " ", "", "\t", "\n", "\r\n", "\x0b", "\u{a0}", "\u{2002}",
        ]);
        let atom = format!("superellipse({sp}{n}{sp})");
        let parts = [
            "round",
            "bevel",
            "notch",
            "squircle",
            "-Exact-continuous",
            "scoop",
            "square",
            &atom,
            &atom,
            "",
            "superellipse(",
            "(())",
        ];
        let mut corner = (0..1 + g.next() % 6)
            .map(|_| g.pick(&parts))
            .collect::<Vec<_>>()
            .join(sp);
        g.mutate(i, &mut corner);
        let mut out = [0; 4];
        let rc = k::ks_corner_shape_check(corner.as_bytes(), &mut out).unwrap();
        let stock = CornerShape::check(&corner);
        let mut linked = [0; 4];
        assert_eq!(
            k::ks_corner_shape_parse(true, corner.as_bytes(), &mut linked).unwrap(),
            stock.is_ok(),
            "linked corner {i} {corner:?}"
        );
        assert_eq!(linked, out);
        let mut native = [0; 4];
        assert_eq!(k::ks_corner_dispatch(state, false, corner.as_bytes(), &mut native).unwrap(),
                   stock.is_ok(), "native corner {i} {corner:?}");
        assert_eq!(native, out);
        let code = match &stock {
            Ok(_) => 0,
            Err(e) if e.contains("needs") => 1,
            Err(e) if e.starts_with("one") => 2,
            Err(e) if e.starts_with("round") => 3,
            Err(_) => 4,
        };
        assert_eq!(rc, code, "corner {i} {corner:?} {stock:?}");
        if let Ok(c) = stock {
            counts[0] += 1;
            assert_eq!(
                out,
                c.0.map(|x| match x {
                    Corner::AppleContinuous => 1u64 << 32,
                    Corner::Superellipse(f) => f.to_bits() as u64,
                }),
                "corner bits {i} {corner:?}"
            );
            assert_eq!(
                css(|v| k::ks_corner_shape_css(&out, v).unwrap()),
                c.css(),
                "corner css {i} {corner:?}"
            );
        }
        let len = format!("{n}{}", g.pick(&["", "px", "PX", "%", "%", "em", ""]));
        let radius = g.pick(&[
            &len,
            &len,
            "closest-side",
            "farthest-side",
            "",
            "20px",
            "calc(1px)",
        ]);
        let pos = g.pick(&[
            "",
            " at center",
            " at 0 50%",
            " at -1 2",
            " at ",
            " at center center",
        ]);
        let mut s = match g.next() % 8 {
            0 => format!("circle({radius}{pos})"),
            1 => format!("ellipse({radius}{sp}{len}{pos})"),
            2 => format!(
                "inset({}{}{})",
                vec![len.as_str(); g.next() % 6].join(sp),
                sp,
                g.pick(&["", "round 2", "round -1", "round 0 0"])
            ),
            3 => format!(
                "polygon({}{}{}0, 2 3)",
                g.pick(&["evenodd,", "nonzero,", "", "x,"]),
                len,
                sp
            ),
            4 => format!("circle({len})"),
            5 => format!("ellipse({pos})"),
            6 => g
                .pick(&[
                    "none",
                    "circle(at center)",
                    "inset(1 2 3)",
                    "inset(1 2 3 4 round 5)",
                    "polygon(0 0)",
                ])
                .into(),
            _ => format!("inset({len})"),
        };
        if i % 8192 == 0 {
            s = format!("polygon({})", vec!["0 0"; 63 + g.next() % 4].join(","))
        }
        g.mutate(i, &mut s);
        let orig = ShapeOutside::parse(&s).map(|v| v.css());
        let len = k::ks_css_shape_parse(s.as_bytes(), &mut shape).unwrap() as usize;
        let actual =
            (len > 0).then(|| css(|v| k::ks_css_shape_css(&shape[..len], true, v).unwrap()));
        assert_eq!(actual, orig, "shape {i} {s:?}");
        let used = k::ks_shape_outside_parse(s.as_bytes(), &mut shape).unwrap() as usize;
        assert_eq!(used, len, "outside {i} {s:?}");
        if used > 0 {
            assert_eq!(
                Some(css(|b| k::ks_shape_outside_css(&shape[..used], b).unwrap())),
                orig,
                "outside css {i} {s:?}"
            );
        }
        counts[1] += u64::from(len > 0);
        let mut clip = match g.next() % 6 {
            0 | 1 => s.clone(),
            2 => format!(
                "{}({}#{}{}){}",
                g.pick(&["url", "URL", "Url"]),
                sp,
                g.pick(&["", "a", "'q", "a b", "a)", "ü", "q\0"]),
                sp,
                g.pick(&["", " none", " blue", ""])
            ),
            _ => {
                let verb = g.pick(&[
                    "L", "l", "C", "Z", "s", "H", "q", "V", "T", "m", "A", "zM", "X",
                ]);
                let tail = g.pick(&["", "1 2", "1,2,3,4", "1 2 3 4 5 6", "6 45 0 1 2 3"]);
                let q = g.pick(&["'", "\"", ""]);
                format!(
                    "path({}{q}M0 1{verb}{n}{sp}{tail}{q})",
                    g.pick(&["", "nonzero,", "evenodd,", "Nonzero,", "winding,", ""])
                )
            }
        };
        g.mutate(i, &mut clip);
        let expected =
            ClipPath::parse(&clip).map(|v| (v.css(), v.rule() as u32, v.commands().len()));
        let v =
            k::ks_clip_path_grammar(clip.as_bytes(), &mut shape, &mut rows, &mut commands).unwrap();
        assert_ne!(v.tag, 5, "workspace {i} {clip:?}");
        let actual = (v.tag < 4).then(|| {
            let id = if v.tag == 1 {
                &clip.as_bytes()[v.url as usize..][..v.commands as usize]
            } else {
                &[]
            };
            let m = if v.tag == 2 { v.commands as usize } else { 0 };
            (
                css(|b| {
                    k::ks_clip_path_css(
                        v.tag,
                        v.rule,
                        id,
                        &shape[..v.shape as usize],
                        &rows[..m * 7],
                        b,
                    )
                    .unwrap()
                }),
                v.rule,
                m,
            )
        });
        assert_eq!(actual, expected, "clip {i} {clip:?}");
        let mut copied = [0; 128];
        let saved = k::ks_clip_path_parse(
            true,
            clip.as_bytes(),
            &mut shape,
            &mut rows,
            &mut commands,
            &mut copied,
        )
        .unwrap();
        assert_eq!(saved.tag, v.tag, "clip retention {i} {clip:?}");
        let mut id = [0; 128];
        let normal = k::ks_clip_dispatch(state, false, clip.as_bytes(), &mut shape, &mut rows, &mut commands, &mut id).unwrap();
        assert_eq!((normal.tag, normal.commands, normal.rule, normal.shape, id),
                   (saved.tag, saved.commands, saved.rule, saved.shape, copied), "native clip {i} {clip:?}");
        if saved.tag == 1 {
            assert_eq!(
                &copied[..saved.commands as usize],
                &clip.as_bytes()[v.url as usize..][..v.commands as usize]
            );
        }
        counts[2] += u64::from(v.tag < 4);
        if i < 256 && std::str::from_utf8(&[i as u8]).is_err() {
            let invalid = [i as u8];
            assert_ne!(k::ks_corner_shape_check(&invalid, &mut out).unwrap(), 0);
            assert_eq!(k::ks_css_shape_parse(&invalid, &mut shape).unwrap(), 0);
            assert_eq!(
                k::ks_clip_path_grammar(&invalid, &mut shape, &mut rows, &mut commands)
                    .unwrap()
                    .tag,
                4
            );
        }
    }
    println!("{attempts} {} {} {}", counts[0], counts[1], counts[2]);
    println!("{:?}", exact_svg_parse::path::ks_stats());
}
