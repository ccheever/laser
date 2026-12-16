// Reproduce the audit load with a new host face on every miss. Include
// indexed reads of old entries after each table growth.
use exact_layout::{
    BidiLevel, FeatureSetId, FontId, FontMetrics, Lang, Script, ShapeRequest, Shaper,
};
use std::time::Instant;

macro_rules! implementation {
    ($name:ident, $api:ident) => {
        fn $name(n: usize) -> (u128, Vec<(String, u16)>) {
            use $api::{
                AndroidShaper, AndroidShaperBridge, HostGlyph, HostShapeRequest, HostShapedRun,
            };
            struct Host(usize);
            impl AndroidShaperBridge for Host {
                fn shape_run(&mut self, _: &HostShapeRequest<'_>) -> HostShapedRun {
                    self.0 += 1;
                    HostShapedRun {
                        glyphs: vec![HostGlyph {
                            id: self.0 as u32,
                            face_key: format!("face-{}", self.0),
                            advance: 1.,
                            x_offset: 0.,
                            y_offset: 0.,
                            utf16_index: 1,
                        }],
                        total_advance: 1.,
                    }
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
            let mut a = AndroidShaper::new(Host(0));
            let q = ShapeRequest {
                paragraph: "abc",
                shared: None,
                target: 1..2,
                context: 0..3,
                font: FontId(0).at_size(12.),
                level: BidiLevel(0),
                features: FeatureSetId(0),
                script: Script(0),
                lang: Lang(0),
            };
            let start = Instant::now();
            for i in 1..=n {
                let run = a.shape(&q);
                assert_eq!(
                    (run.font.0, run.glyphs[0].id, run.glyphs[0].cluster),
                    (i as u32, i as u32, 1)
                );
                if i.is_power_of_two() {
                    assert_eq!(a.fonts.face_key(FontId(1)), ("face-1", 400));
                    assert_eq!(a.fonts.intern("face-1", 700), 1);
                }
            }
            assert_eq!(a.bridge.0, n);
            (start.elapsed().as_nanos(), a.fonts.faces().to_vec())
        }
    };
}
implementation!(stock, exact_text_android);
implementation!(port, ta_adapter);
fn main() {
    for n in [1000, 2000, 4000, 8000] {
        let (rust, a) = stock(n);
        let (k, b) = port(n);
        assert_eq!(a.len(), n + 1);
        assert_eq!(a, b);
        println!("{n} {rust} {k} {}", a.len());
    }
}
