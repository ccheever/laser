fn strings() {
    use ShadowQualityFault::*;
    let mut data = Vec::new();
    let mut emit = |s: &str| {
        data.extend((s.len() as u32).to_le_bytes());
        data.extend(s.as_bytes());
    };
    for n in 0..=3 {
        emit(&shadow_receiver_wgsl(n));
        for writer in [text_standard, text_high] {
            let mut text = String::new();
            writer(&mut text, &Shadows::new().cascades(n));
            emit(&text);
        }
    }
    for s in SHADOW_PASSES {
        emit(s);
    }
    emit(SHADOW_HIGH_CORE_WGSL);
    let sample = SHADOW_HIGH_CORE_WGSL
        .lines()
        .filter(|s| {
            s.starts_with("let angle =")
                || s.starts_with("let dz_duv =")
                || s.starts_with("let dz_n =")
                || s.starts_with("if (blend_uv >")
        })
        .collect::<Vec<_>>()
        .join("\n");
    let text = format!("é\n{sample}\n{sample}\n");
    emit(&text);
    for fault in [
        Some(SkipVogelRotation),
        Some(SkipReceiverPlaneBias),
        Some(SkipCascadeBlend),
        None,
    ] {
        emit(&apply_high_shadow_fault(text.clone(), fault));
    }
    std::fs::write("strings.bin", data).unwrap();
}

mod recording {
    use exact_game_3d::{Shadows, SHADOW_PASSES};
    const NAMES: [&str; 3] = SHADOW_PASSES;
    struct Solids<M> {
        local_shadows: Option<M>,
        unbiased: bool,
    }
    type PipelineId = usize;
    struct Pipeline(u32, u32, u32, Vec<u32>);
    enum SolidsFault {
        CastersUnbiased,
    }
    enum Sampled {
        Depth,
    }
    type Filter = u32;
    struct Registrar<'a>(&'a mut Vec<u32>, usize);
    impl Registrar<'_> {
        fn depth_passes(&mut self, names: &[&str], size: [u32; 2]) {
            assert_eq!(size[0], size[1]);
            assert_eq!(names, &SHADOW_PASSES[..self.1]);
            self.0.extend([1, names.len() as u32, size[0]]);
        }
        fn comparison_sampler(&mut self, slot: u32, filter: Filter) {
            assert_eq!(filter, 42);
            self.0.extend([2, slot, 0]);
        }
        fn pipeline(&mut self, p: Pipeline) -> usize {
            if p.0 == 3 {
                assert_eq!(p.3, (0..self.1 as u32).collect::<Vec<_>>());
            }
            self.0.extend([p.0, p.1, p.2]);
            self.0.len()
        }
    }
    impl Solids<()> {
        fn colour(&self, kind: usize, entry: &'static str) -> Pipeline {
            let idx = ["lit_opaque_sun", "lit_cutout_sun"]
                .iter()
                .position(|&x| x == entry)
                .unwrap();
            Pipeline(3, kind as u32, idx as u32, vec![])
        }
        fn depth(&self, kind: usize) -> Pipeline {
            Pipeline(4, kind as u32, 0, vec![])
        }
        fn fault(&self, _: SolidsFault) -> bool {
            self.unbiased
        }
    }
    impl Pipeline {
        fn samples(mut self, n: u32, name: &str, _: Sampled) -> Self {
            assert_eq!(name, SHADOW_PASSES[n as usize]);
            self.3.push(n);
            self
        }
        fn depth_bias(mut self, b: i32, slope: f32) -> Self {
            assert_eq!(b, 0);
            self.2 = slope.to_bits();
            self
        }
    }
    include!("declarations.rs");
    pub fn plans() {
        let mut data = vec![];
        for cascades in 1..=3 {
            for local in [false, true] {
                for unbiased in [false, true] {
                    let mut trace = vec![];
                    let s = Shadows::new().cascades(cascades).size(256 * cascades);
                    let solids = Solids {
                        local_shadows: local.then_some(()),
                        unbiased,
                    };
                    let mut ids = vec![];
                    declare_rigid(
                        &solids,
                        &mut Registrar(&mut trace, cascades as usize),
                        (&s, 42),
                        &mut ids,
                    );
                    assert_eq!(ids.len(), 8);
                    let n = trace.len() as u32;
                    trace.resize(30, 99);
                    for v in [cascades, s.size, local as u32, unbiased as u32, n]
                        .into_iter()
                        .chain(trace)
                    {
                        data.extend(v.to_le_bytes());
                    }
                }
            }
        }
        std::fs::write("plans.bin", data).unwrap();
    }
}
