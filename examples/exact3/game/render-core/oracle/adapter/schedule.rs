// Synchronous conversions. All indices here refer to a loan of this call's
// inputs. The original Rust names and matrix storage survive publication.
use crate::rc_native as k;

impl PassCamera {
    pub(crate) fn resolve<'a>(
        &'a self,
        view: &'a [f32; 16],
        screen: &'a [f32; 16],
    ) -> &'a [f32; 16] {
        let (tag, matrix) = match self {
            Self::View => (0, None),
            Self::Matrix(m) => (1, Some(m)),
            Self::Screen => (2, None),
        };
        [Some(view), matrix, Some(screen)]
            [k::rc_pass_camera_resolve(tag, 1, 0, 2).unwrap() as usize]
            .unwrap()
    }
}

pub(crate) fn screen_matrix(pixels: [u32; 2], scale: f32) -> [f32; 16] {
    let mut words = [0; 16];
    match k::rc_screen_matrix(pixels[0], pixels[1], scale.to_bits(), &mut words).unwrap() {
        0 => words.map(f32::from_bits),
        258 => crate::refusal::view_empty(pixels[0], pixels[1]),
        _ => unreachable!(),
    }
}

impl PassTarget {
    fn loan(self) -> (k::RcPassTarget, &'static str) {
        let (tag, s, [width, height]) = match self {
            Self::View => (0, "", [0, 0]),
            Self::Depth(s, size) => (1, s, size),
            Self::Color(s, size) => (2, s, size),
            Self::Linear(s, size) => (3, s, size),
        };
        (
            k::RcPassTarget {
                tag,
                name: u32::from(tag != 0),
                width,
                height,
            },
            s,
        )
    }

    fn read(tag: u32, name: u32, width: u32, height: u32, loan: &'static str) -> Self {
        let s = ["", loan][name as usize];
        match tag {
            0 => Self::View,
            1 => Self::Depth(s, [width, height]),
            2 => Self::Color(s, [width, height]),
            3 => Self::Linear(s, [width, height]),
            _ => unreachable!(),
        }
    }

    pub(crate) fn extent(self, pixels: [u32; 2]) -> [u32; 2] {
        let e = k::rc_pass_target_extent(self.loan().0, pixels[0], pixels[1]).unwrap();
        [e.width, e.height]
    }

    pub(crate) fn color_format(self, encoded: Format) -> Format {
        [encoded, crate::LINEAR_FORMAT]
            [k::rc_pass_target_color_format(self.loan().0.tag, 0, 1).unwrap() as usize]
    }
}

pub(crate) fn validate_tile_rect(name: &str, extent: [u32; 2], rect: [u32; 4]) {
    let [x, y, w, h] = rect;
    assert!(
        k::rc_validate_tile_rect(extent[0], extent[1], x, y, w, h).unwrap(),
        "pass `{name}` tile [{x}, {y}, {w}, {h}] is outside target extent {extent:?}"
    );
}

impl ScheduledPass {
    const fn from_default(p: k::RcScheduledPass) -> Self {
        Self {
            name: ["", "color", "depth"][p.name as usize],
            role: [Role::Color, Role::DepthOnly][p.role as usize],
            camera: [PassCamera::View, PassCamera::Screen][p.camera as usize],
            target: [PassTarget::View][p.target as usize],
            clear_color: if p.has_color != 0 {
                Some([
                    f32::from_bits(p.red),
                    f32::from_bits(p.green),
                    f32::from_bits(p.blue),
                    f32::from_bits(p.alpha),
                ])
            } else {
                None
            },
            clear_depth: p.clear_depth != 0,
            color_only: p.color_only != 0,
            reads: &[],
            post: None,
            depth_from: None,
            encoded_only: p.encoded_only != 0,
            tile: None,
            clear_only: p.clear_only != 0,
        }
    }
    pub fn color() -> Self {
        Self::from_default(k::rc_scheduled_pass_color().unwrap())
    }
    pub fn depth_only() -> Self {
        Self::from_default(k::rc_scheduled_pass_depth_only().unwrap())
    }
    pub fn named(mut self, name: &'static str) -> Self {
        let mut p = k::RcScheduledPass::default();
        assert!(k::rc_scheduled_pass_named(&mut p, 3).unwrap());
        self.name = [self.name, "color", "depth", name][p.name as usize];
        self
    }
    pub fn camera(mut self, matrix: [f32; 16]) -> Self {
        let mut p = k::RcScheduledPass::default();
        assert!(k::rc_scheduled_pass_camera(&mut p, 0).unwrap());
        self.camera = [
            self.camera,
            PassCamera::Matrix([matrix][p.matrix as usize]),
            PassCamera::Screen,
        ][p.camera as usize];
        self
    }
    pub fn screen(mut self) -> Self {
        let mut p = k::RcScheduledPass::default();
        assert!(k::rc_scheduled_pass_screen(&mut p).unwrap());
        self.camera = [PassCamera::View, self.camera, PassCamera::Screen][p.camera as usize];
        self
    }
    pub fn target(mut self, target: PassTarget) -> Self {
        let mut p = k::RcScheduledPass::default();
        let (t, s) = target.loan();
        assert!(k::rc_scheduled_pass_target(&mut p, t).unwrap());
        self.target = PassTarget::read(p.target, p.target_name, p.width, p.height, s);
        self
    }
    pub fn depth_from(mut self, target: PassTarget) -> Self {
        let mut p = k::RcScheduledPass {
            clear_depth: self.clear_depth as u8,
            ..Default::default()
        };
        let (t, s) = target.loan();
        assert!(k::rc_scheduled_pass_depth_from(&mut p, t).unwrap());
        self.depth_from = (p.has_depth_from != 0).then(|| {
            PassTarget::read(p.depth_from, p.depth_name, p.depth_width, p.depth_height, s)
        });
        self.clear_depth = p.clear_depth != 0;
        self
    }
    pub fn color_only(mut self) -> Self {
        let mut p = k::RcScheduledPass::default();
        assert!(k::rc_scheduled_pass_color_only(&mut p).unwrap());
        self.color_only = p.color_only != 0;
        self
    }
    pub fn encoded_only(mut self) -> Self {
        let mut p = k::RcScheduledPass::default();
        assert!(k::rc_scheduled_pass_encoded_only(&mut p).unwrap());
        self.encoded_only = p.encoded_only != 0;
        self
    }
    pub fn clear_only(mut self) -> Self {
        let mut p = k::RcScheduledPass::default();
        assert!(k::rc_scheduled_pass_clear_only(&mut p).unwrap());
        self.clear_only = p.clear_only != 0;
        self
    }
    pub fn tile(mut self, [x, y, width, height]: [u32; 4]) -> Self {
        let mut p = k::RcScheduledPass::default();
        assert!(k::rc_scheduled_pass_tile(
            &mut p,
            k::RcTile {
                x,
                y,
                width,
                height
            }
        )
        .unwrap());
        self.tile = (p.has_tile != 0).then_some([p.x, p.y, p.tile_width, p.tile_height]);
        self
    }
    pub fn clear(mut self, color: Option<[f32; 4]>, depth: bool) -> Self {
        let mut p = k::RcScheduledPass::default();
        let [r, g, b, a] = color.unwrap_or_default().map(f32::to_bits);
        assert!(
            k::rc_scheduled_pass_clear(&mut p, color.is_some() as u8, depth as u8, r, g, b, a)
                .unwrap()
        );
        self.clear_color =
            (p.has_color != 0).then(|| [p.red, p.green, p.blue, p.alpha].map(f32::from_bits));
        self.clear_depth = p.clear_depth != 0;
        self
    }
    pub fn reads(mut self, reads: &'static [&'static str]) -> Self {
        let mut p = k::RcScheduledPass::default();
        assert!(k::rc_scheduled_pass_reads(&mut p, 0, reads.len().try_into().unwrap()).unwrap());
        self.reads = &reads[p.reads as usize..][..p.read_count as usize];
        self
    }
    fn post_words(&self) -> k::RcScheduledPass {
        let mut p = k::RcScheduledPass::default();
        if let Some(post) = self.post {
            p.pipeline = post.pipeline.get();
            p.ordinal = post.ordinal;
        }
        p
    }
    fn with_post(mut self, p: k::RcScheduledPass) -> Self {
        self.post = std::num::NonZeroU32::new(p.pipeline).map(|pipeline| PostDraw {
            pipeline,
            ordinal: p.ordinal,
        });
        self
    }
    pub fn step(self, pipeline: crate::PipelineId) -> Self {
        let mut p = self.post_words();
        match k::rc_scheduled_pass_step(&mut p, pipeline.0).unwrap() {
            0 => self.with_post(p),
            1 => panic!("select an effect before its step"),
            2 => panic!("a step pipeline fits its tag"),
            _ => unreachable!(),
        }
    }
    pub fn effect_ordinal(&self) -> Option<u32> {
        let p = self.post_words();
        k::rc_scheduled_pass_effect_ordinal(p.pipeline, p.ordinal)
            .unwrap()
            .try_into()
            .ok()
    }
    pub fn effect(self, ordinal: u32) -> Self {
        let mut p = self.post_words();
        assert!(k::rc_scheduled_pass_effect(&mut p, ordinal).unwrap());
        self.with_post(p)
    }
}
impl Pass<'_> {
    pub fn step(&self) -> Option<crate::PipelineId> {
        let p = self.pass.post_words();
        k::rc_pass_step(p.pipeline)
            .unwrap()
            .try_into()
            .ok()
            .map(crate::PipelineId)
    }
}

impl ScheduledPass {
    pub(crate) fn fitted_pass(
        name: &'static str,
        [width, height]: [u32; 2],
        matrix: [f32; 16],
        tile: Option<[u32; 4]>,
        clear: bool,
    ) -> Self {
        let [x, y, w, h] = tile.unwrap_or_default();
        let p = k::rc_fitted_pass(
            3,
            0,
            width,
            height,
            tile.is_some(),
            clear,
            k::RcTile {
                x,
                y,
                width: w,
                height: h,
            },
        )
        .unwrap();
        let names = ["", "color", "depth", name];
        Self {
            name: names[p.name as usize],
            role: [Role::Color, Role::DepthOnly][p.role as usize],
            camera: [
                PassCamera::View,
                PassCamera::Matrix([matrix][p.matrix as usize]),
                PassCamera::Screen,
            ][p.camera as usize],
            target: PassTarget::read(
                p.target,
                1,
                p.width,
                p.height,
                names[p.target_name as usize],
            ),
            clear_color: (p.has_color != 0)
                .then(|| [p.red, p.green, p.blue, p.alpha].map(f32::from_bits)),
            clear_depth: p.clear_depth != 0,
            color_only: p.color_only != 0,
            reads: &[],
            post: None,
            depth_from: None,
            encoded_only: p.encoded_only != 0,
            tile: (p.has_tile != 0).then_some([p.x, p.y, p.tile_width, p.tile_height]),
            clear_only: p.clear_only != 0,
        }
    }
}
