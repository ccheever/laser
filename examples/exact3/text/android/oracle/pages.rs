// Compile the adapter with 64-byte loans. This exercises the production
// multi-loan protocol on ordinary Rust strings, including a split cluster.
use exact_layout::{
    BidiLevel, FeatureSetId, FontId, FontMetrics, FontStyle, Script, ShapeRequest, Shaper,
};
macro_rules! client {
    ($name:ident,$api:ident) => {
        fn $name() -> Vec<String> {
            use $api::{
                AndroidShaper, AndroidShaperBridge, HostGlyph, HostShapeRequest, HostShapedRun,
                Utf16Map,
            };
            #[derive(Default)]
            struct Host(Vec<String>, bool);
            impl AndroidShaperBridge for Host {
                fn shape_run(&mut self, q: &HostShapeRequest<'_>) -> HostShapedRun {
                    self.0.push(format!("{q:?}"));
                    let mut run = HostShapedRun::default();
                    if !self.1 {
                        for (i, u) in [65, 64, 63, 61, 66, 67, 128, u32::MAX, 62, 2]
                            .into_iter()
                            .enumerate()
                        {
                            run.glyphs.push(HostGlyph {
                                id: i as u32,
                                face_key: match i % 4 {
                                    0 => "雪".repeat(50),
                                    1 => String::new(),
                                    2 => "a".repeat(150),
                                    _ => "\0literal".into(),
                                },
                                advance: 1.,
                                x_offset: 0.,
                                y_offset: -0.,
                                utf16_index: u,
                            });
                        }
                    }
                    run
                }
                fn font_metrics(&mut self, k: &str, _: f32, w: u16) -> FontMetrics {
                    self.0.push(format!("{k:?} {w}"));
                    FontMetrics {
                        ascent: 1.,
                        descent: 2.,
                        line_gap: 3.,
                        x_height: 4.,
                        alphabetic_baseline: 5.,
                        ideographic_baseline: 6.,
                        hanging_baseline: 7.,
                    }
                }
                fn word_boundaries(&mut self, t: &str, tag: &str) -> Option<Vec<usize>> {
                    self.0.push(tag.into());
                    Some(vec![
                        t.len(),
                        65,
                        64,
                        62,
                        63,
                        128,
                        123,
                        0,
                        61,
                        64,
                        t.len() + 1,
                        usize::MAX,
                    ])
                }
                fn provider_version(&self) -> String {
                    "oversized".into()
                }
            }
            let mut a = AndroidShaper::new(Host::default());
            let mut out = vec![];
            let lang = a.fonts.lang(&"文".repeat(40));
            assert_eq!(a.fonts.lang(&"文".repeat(40)), lang);
            out.push(format!("{:?}", a.fonts.lang_tag(lang)));
            for s in [
                "\0literal".into(),
                "雪".repeat(50),
                "雪".repeat(50),
                "a".repeat(150),
                "\0".into(),
            ] {
                let id = a.fonts.intern(&s, 310);
                out.push(format!("{id} {:?}", a.fonts.face_key(FontId(id))));
            }
            let font = FontId::custom_stack(9, true);
            for members in [
                vec!["A".repeat(130)],
                vec!["family:".into(), "Display".repeat(50)],
                vec!["family:長".repeat(50)],
                vec!["\0a".into()],
            ] {
                a.fonts.register_custom_stack(9, members);
                for w in [0, 400, 600, 65535] {
                    let f = a.fonts.resolve_font(font, 12., w);
                    let key = a.fonts.face_key(f).0.to_owned();
                    assert_eq!(a.fonts.intern(&key, 700), f.0);
                    out.push(format!("{f:?} {key}"));
                }
            }
            a.fonts
                .register_custom_stack(9, vec!["family:".into(), "Display".repeat(50)]);
            a.metrics(font);
            let style = FontStyle {
                font,
                size: 12.,
                weight: 600,
                features: FeatureSetId(0),
            };
            let mut map = Utf16Map::default();
            for text in [
                format!("{}🌎a\u{301}{}", "a".repeat(62), "x".repeat(4100)),
                format!("{}\u{301}👩‍💻{}", "a".repeat(64), "x".repeat(4200)),
                "x".repeat(64),
                "a".into(),
            ] {
                map.fill(&text);
                for i in (0..=text.len() + 1).chain([u32::MAX as usize, 1usize << 32, usize::MAX]) {
                    out.push(format!(
                        "{} {} {}",
                        map.unit_len(),
                        map.byte(i),
                        map.unit(i)
                    ));
                }
                if text.len() <= 64 {
                    continue;
                }
                out.push(format!("{:?}", a.word_boundaries(&text, lang)));
                for empty in [false, true] {
                    a.bridge.1 = empty;
                    out.push(format!("{:?}", a.fallback(&text, &style, lang)));
                    for (c, t) in [
                        (0..text.len(), 1..text.len()),
                        (1..text.len(), 2..50),
                        (2..6, 2..6),
                        (62..65, 63..65),
                        (1..usize::MAX, 2..7),
                        (0..6, 3..3),
                    ] {
                        for level in [0, 1] {
                            let q = ShapeRequest {
                                paragraph: &text,
                                shared: None,
                                target: t.clone(),
                                context: c.clone(),
                                font: font.at_size(12.),
                                features: FeatureSetId(0),
                                level: BidiLevel(level),
                                lang,
                                script: Script(0),
                            };
                            out.push(format!("{:?}", a.shape(&q)));
                        }
                    }
                }
            }
            a.fonts.register_custom_stack(9, vec!["short".into()]);
            let id = a.fonts.resolve_font(font, 12., 600);
            out.push(format!("{:?} {:?}", a.fonts.face_key(id), a.fonts.faces()));
            out.extend(a.bridge.0);
            out
        }
    };
}
client!(stock, exact_text_android);
client!(port, ta_adapter);
fn main() {
    let a = stock();
    let b = port();
    for (n, (x, y)) in a.iter().zip(&b).enumerate() {
        assert_eq!(x, y, "observation {n}")
    }
    assert_eq!(a.len(), b.len());
    println!("{}", a.len());
}
