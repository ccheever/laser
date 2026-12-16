use exact_layout::{BidiLevel, FeatureSetId, Script};
use exact_text_android::HostGlyph;
struct Extra(u32);
impl AndroidShaperBridge for Extra {
    fn shape_run(&mut self, q: &HostShapeRequest<'_>) -> HostShapedRun {
        let mut run = HostShapedRun::default();
        if self.0 == 0 {
            return run;
        }
        for (n, (i, c)) in q.context.char_indices().enumerate() {
            let face = match self.0 {
                1 => "",
                2 => {
                    if n % 2 == 0 {
                        "a"
                    } else {
                        "b"
                    }
                }
                _ => "special",
            };
            run.glyphs.push(HostGlyph {
                id: c as u32,
                face_key: face.into(),
                advance: 1.5,
                x_offset: -0.,
                y_offset: -2.,
                utf16_index: q.context[..i].encode_utf16().count() as u32,
            });
            if n == 12 {
                break;
            }
        }
        if self.0 == 4 {
            // Repeated first offset away from zero. Stable order supplies
            // two different faces on either side of the leading gap.
            run.glyphs[0].utf16_index = 1;
            run.glyphs[0].face_key = "first".into();
        }
        if self.0 == 3 {
            run.glyphs.reverse()
        }
        run
    }
    fn font_metrics(&mut self, _: &str, size: f32, w: u16) -> FontMetrics {
        FontMetrics {
            ascent: size,
            descent: w as f32,
            line_gap: 3.,
            x_height: 4.,
            alphabetic_baseline: 5.,
            ideographic_baseline: 6.,
            hanging_baseline: 7.,
        }
    }
    fn word_boundaries(&mut self, t: &str, _: &str) -> Option<Vec<usize>> {
        (self.0 != 0).then(|| vec![usize::MAX, t.len() + 1, t.len(), 1, 2, 0, 0, 3, 4, 5])
    }
    fn provider_version(&self) -> String {
        "test".into()
    }
}
fn request(t: &str) -> ShapeRequest<'_> {
    ShapeRequest {
        paragraph: t,
        shared: None,
        target: 0..t.len(),
        context: 0..t.len(),
        font: FontId(0),
        level: BidiLevel(0),
        features: FeatureSetId(0),
        script: Script(0),
        lang: Lang(0),
    }
}
fn extra() {
    let mut a = Probe::new(Extra(1));
    a.log(vec![0], "", vec![1]);
    a.capabilities();
    for s in ["", "ar", "th", "ar", "🌍"] {
        a.tag(s);
    }
    for i in [0, 1, 3, 4, u32::MAX] {
        let s = a.fonts.lang_tag(Lang(i));
        let id = if s.is_empty() { 0 } else { i };
        a.log(vec![6, i], "", vec![id]);
    }
    for s in ["sans-serif", "abc", "abc", "sans-serif:bold", ""] {
        let id = a.inner.fonts.intern(s, 313);
        a.log(vec![1, 313], s, vec![id]);
    }
    for names in [
        vec!["family:名", "serif"],
        vec!["family:Q"],
        vec!["plain"],
        vec![""],
        vec![],
    ] {
        let mut v = vec![3, 9];
        v.extend(names.iter().map(|x| x.len() as u32));
        a.inner
            .fonts
            .register_custom_stack(9, names.iter().map(|x| x.to_string()).collect());
        a.log(v, &names.concat(), vec![1]);
        for italic in [false, true] {
            for w in [
                0, 99, 100, 101, 399, 400, 401, 599, 600, 601, 900, 901, 65535,
            ] {
                let font = FontId::custom_stack(9, italic);
                let r = a.inner.fonts.resolve_font(font, 13., w);
                a.log(
                    vec![2, font.0, 13f32.to_bits(), w.into()],
                    "",
                    vec![r.0, r.size().to_bits()],
                );
            }
        }
    }
    for f in [
        FontId(0),
        FontId(321),
        FontId::generic(1, true),
        FontId::generic(2, false),
        FontId::generic(7, false),
        FontId::custom_stack(8, true),
    ] {
        for w in [400, 599, 600, 700] {
            let r = a.inner.fonts.resolve_font(f, 0., w);
            a.log(vec![2, f.0, 0, w.into()], "", vec![r.0, r.size().to_bits()]);
        }
        a.metrics(f);
        a.metrics(f);
        a.metrics(f.at_size(15.));
        a.inner.fonts.clear_environment_caches();
        a.log(vec![8], "", vec![1]);
        a.metrics(f);
    }
    for i in [0, 1, 2, 300, u32::MAX] {
        let f = a.fonts.face_key(FontId(i));
        let id = a
            .fonts
            .faces()
            .iter()
            .position(|(s, w)| s == f.0 && *w == f.1)
            .unwrap();
        a.log(vec![5, i], "", vec![id as u32]);
    }
    a.catalogue();
    drop(a);
    for mode in 0..4 {
        let mut a = Probe::new(Extra(mode));
        let l = a.tag("th");
        a.word_boundaries("é𝄞語", l);
        a.word_boundaries("", Lang(999));
        let s = FontStyle {
            font: FontId(0),
            size: 16.,
            weight: 400,
            features: FeatureSetId(0),
        };
        for text in [
            "",
            "a",
            "abc",
            "a b",
            " ",
            "🚀",
            "\r\n\u{300}a\r\u{300}",
            "\u{600}A\u{600}ह",
            "ᄀ가ᅡᆨᆨ",
            "ᄀ가ᅡ각ᆨ",
            "ᄀ각",
            "क्\u{301}षा",
            "👩🏾‍🚀",
            "🇦🇧🇨🇩🇪",
        ] {
            a.fallback(text, &s, l);
            let mut q = request(text);
            q.lang = l;
            for _ in 0..3 {
                a.shape(&q);
            }
        }
        for (context, target) in [
            (0..6, 1..5),
            (1..5, 1..5),
            (1..5, 1..5),
            (0..1, 1..5),
            (0..7, 0..1),
            (2..5, 2..5),
            (0..6, 5..1),
            (0..6, 2..5),
            (0..6, 0..usize::MAX),
        ] {
            let mut q = request("x🌍a");
            q.context = context;
            q.target = target;
            a.shape(&q);
        }
        for bits in [0, 0x80000000, 0xbf800000, 0x7f800000, 0x7fc01234] {
            let mut q = request("xy");
            q.font = FontId(1).at_size(f32::from_bits(bits));
            a.shape(&q);
        }
        a.catalogue();
    }
    {
        let mut a = Probe::new(Extra(4));
        let style = FontStyle {
            font: FontId(2),
            size: 12.,
            weight: 511,
            features: FeatureSetId(3),
        };
        a.fallback("abc", &style, Lang(0));
        a.catalogue();
    }
    let mut a = Probe::new(Extra(1));
    let s = FontStyle {
        font: FontId(0),
        size: 16.,
        weight: 400,
        features: FeatureSetId(0),
    };
    for len in [63, 64, 65, 4095, 4096, 4097] {
        let t = "x".repeat(len);
        a.fallback(&t, &s, Lang(0));
        for _ in 0..3 {
            a.shape(&request(&t));
        }
    }
    for t in ["aa", "bb", "cc", "dd", "ee"] {
        a.fallback(t, &s, Lang(0));
    }
    for t in ["aa", "bb", "cc", "dd", "ee"] {
        a.shape(&request(t));
    }
    for t in ["ab", "a", "zz ab", "xxa"] {
        let mut q = request(t);
        if t.len() > 2 {
            q.context = if t.len() == 3 { 2..3 } else { 3..5 };
            q.target = q.context.clone();
        }
        for lvl in [0, 1, 2, 1] {
            q.level = BidiLevel(lvl);
            a.shape(&q);
        }
        q.features = FeatureSetId(2);
        a.shape(&q);
        q.lang = Lang(99);
        a.shape(&q);
        q.font = FontId(1);
        a.shape(&q);
        q.font = FontId(1).at_size(13.);
        a.shape(&q);
    }
}

// A public catalogue can be replaced. Its old metrics follow the fonts
// while cached glyphs belong to the original shaper. Compare via the
// public bridge counts in both native builds.
fn exchanged_fonts() {
    let mut a = AndroidShaper::new(Capture {
        host: Extra(1),
        request: vec![],
        answer: vec![],
        keys: vec![],
    });
    let mut b = AndroidShaper::new(Capture {
        host: Extra(1),
        request: vec![],
        answer: vec![],
        keys: vec![],
    });
    a.shape(&request("hello"));
    a.metrics(FontId(1));
    a.bridge.request.clear();
    std::mem::swap(&mut a.fonts, &mut b.fonts);
    a.shape(&request("hello"));
    assert!(a.bridge.request.is_empty());
    b.metrics(FontId(1));
    assert!(b.bridge.request.is_empty());
    b.shape(&request("hello"));
    assert!(!b.bridge.request.is_empty());
}

// Reusing a fallback must consume the newest matching window first.
// Repeated text and a changing host make both ordering and consumption visible.
struct Distinct(u32);
impl AndroidShaperBridge for Distinct {
    fn shape_run(&mut self, q: &HostShapeRequest<'_>) -> HostShapedRun {
        self.0 += 1;
        if self.0 == 4 {
            assert_eq!(q.face_key, "stack:|Display:italic");
        }
        let mut run = Extra(1).shape_run(q);
        for (i, glyph) in run.glyphs.iter_mut().enumerate() {
            glyph.id = self.0 * 100 + i as u32;
        }
        run
    }
    fn font_metrics(&mut self, _: &str, _: f32, _: u16) -> FontMetrics {
        unreachable!()
    }
    fn word_boundaries(&mut self, _: &str, _: &str) -> Option<Vec<usize>> {
        unreachable!()
    }
    fn provider_version(&self) -> String {
        unreachable!()
    }
}
fn audit_cases() {
    let mut a = Probe::new(Distinct(0));
    let style = FontStyle {
        font: FontId(0),
        size: 12.,
        weight: 400,
        features: FeatureSetId(0),
    };
    let mut q = request("abc");
    q.font = FontId(0).at_size(style.size);
    for _ in 0..2 {
        a.fallback("abc", &style, Lang(0));
    }
    for id in [200, 100, 300] {
        let run = a.shape(&q);
        assert_eq!(
            run.glyphs.iter().map(|g| g.id).collect::<Vec<_>>(),
            [id, id + 1, id + 2]
        );
    }
    a.inner
        .fonts
        .register_custom_stack(9, vec!["family:".into(), "Display".into()]);
    a.log(vec![3, 9, 7, 7], "family:Display", vec![1]);
    q.font = FontId::custom_stack(9, true).at_size(style.size);
    a.shape(&q);
    assert_eq!(a.bridge.host.0, 4);
    a.catalogue();
}
