use g3_native as k;

impl ModelLook {
    // The inline Rust instance lends one row in each table to K.
    fn row(&self) -> k::G3ModelLook {
        k::G3ModelLook {
            model: self.model.0,
            material: self.material,
            has_stand: self.stand_in.is_some() as u8,
            ..Default::default()
        }
    }

    pub(super) fn factors(&self) -> k::G3Override {
        let [base_r, base_g, base_b, base_a] = self.base.unwrap_or_default().map(f32::to_bits);
        let [emissive_r, emissive_g, emissive_b] =
            self.emissive.unwrap_or_default().map(f32::to_bits);
        k::G3Override {
            mask: self.base.is_some() as u32
                | ((self.metallic.is_some() as u32) << 1)
                | ((self.roughness.is_some() as u32) << 2)
                | ((self.emissive.is_some() as u32) << 7),
            base_r,
            base_g,
            base_b,
            base_a,
            emissive_r,
            emissive_g,
            emissive_b,
            metallic: self.metallic.unwrap_or_default().to_bits(),
            roughness: self.roughness.unwrap_or_default().to_bits(),
            ..Default::default()
        }
    }

    fn set(mut self, tag: u32, [a, b, c, d]: [f32; 4]) -> Self {
        let v = k::g3_model_look_factor(
            &self.factors(),
            tag,
            a.to_bits(),
            b.to_bits(),
            c.to_bits(),
            d.to_bits(),
        )
        .unwrap();
        self.base =
            (v.mask & 1 != 0).then(|| [v.base_r, v.base_g, v.base_b, v.base_a].map(f32::from_bits));
        self.emissive = (v.mask & 128 != 0)
            .then(|| [v.emissive_r, v.emissive_g, v.emissive_b].map(f32::from_bits));
        self.metallic = (v.mask & 2 != 0).then(|| f32::from_bits(v.metallic));
        self.roughness = (v.mask & 4 != 0).then(|| f32::from_bits(v.roughness));
        self
    }

    fn effect(mut self, tag: u32, a: u32, b: u32) -> Self {
        self.fx = k::g3_model_look_effect(&self.fx.into(), tag, a, b)
            .unwrap()
            .into();
        self
    }

    pub fn of(model: Model) -> Self {
        let v = k::g3_model_look_of(model.0, 0, 0).unwrap();
        Self {
            model: Model(v.model),
            material: v.material,
            base: None,
            emissive: None,
            metallic: None,
            roughness: None,
            stand_in: None,
            fx: k::g3_model_look_default().unwrap().into(),
        }
    }
    pub fn material(mut self, index: u32) -> Self {
        self.material = k::g3_model_look_material(&self.row(), index)
            .unwrap()
            .material;
        self
    }
    pub fn base(self, colour: [f32; 4]) -> Self {
        self.set(1, colour)
    }
    pub fn emissive(self, [r, g, b]: [f32; 3]) -> Self {
        self.set(128, [r, g, b, 0.])
    }
    pub fn metallic(self, value: f32) -> Self {
        self.set(2, [value, 0., 0., 0.])
    }
    pub fn roughness(self, value: f32) -> Self {
        self.set(4, [value, 0., 0., 0.])
    }
    pub fn stand_in(mut self, solid: Solid) -> Self {
        let v = k::g3_model_look_stand_in(&self.row(), 0).unwrap();
        self.stand_in = (v.has_stand != 0).then(|| [solid][v.stand_in as usize].clone());
        self
    }
    pub fn grow(mut self, t: crate::GrowTrack) -> Self {
        let t = k::G3GrowTrack {
            start_tick: t.start_tick,
            duration_ticks: t.duration_ticks,
            from_scale: t.from_scale.to_bits(),
            to_scale: t.to_scale.to_bits(),
        };
        self.fx = k::g3_model_look_grow(&self.fx.into(), &t).unwrap().into();
        self
    }
    pub fn sway(self, a: f32) -> Self {
        self.effect(2, a.to_bits(), 0)
    }
    pub fn surface_fx(self, fx: crate::SurfaceEffect, a: f32) -> Self {
        self.effect(4, a.to_bits(), fx as u32)
    }
    pub fn opacity(self, a: f32) -> Self {
        self.effect(8, a.to_bits(), 0)
    }
    pub fn clearcoat(self, a: f32) -> Self {
        self.effect(16, a.to_bits(), 0)
    }
    pub fn rim(self, a: f32) -> Self {
        self.effect(32, a.to_bits(), 0)
    }
    pub fn distance_range(self, a: f32, b: f32) -> Self {
        self.effect(64, a.to_bits(), b.to_bits())
    }
    pub fn translucency(self, a: f32) -> Self {
        self.effect(512, a.to_bits(), 0)
    }
    pub fn all_materials(self) -> Self {
        self.effect(128, 0, 0)
    }
    pub fn cast_shadows(self, cast: bool) -> Self {
        self.effect(256, cast as u32, 0)
    }
    fn query(&self) -> k::G3Progress {
        k::g3_model_look_query(&self.fx.into()).unwrap()
    }
    pub(crate) fn casts_shadows(&self) -> bool {
        self.query().detail & 1 != 0
    }
    pub(crate) fn grow_end(&self) -> Option<exact_game_core::Tick> {
        let q = self.query();
        (q.detail & 2 != 0).then_some(exact_game_core::Tick(q.completed))
    }
    pub(crate) fn animated_surface(&self) -> bool {
        self.query().detail & 4 != 0
    }
    pub(crate) fn has_effects(&self) -> bool {
        self.query().detail & 8 != 0
    }
    pub(crate) fn pack_override(&self, first_row: Option<u32>) -> [u8; 128] {
        let mut words = [0; 32];
        assert!(k::g3_model_look_pack(
            &self.row(),
            &self.factors(),
            &self.fx.into(),
            first_row.unwrap_or(0),
            &mut words
        )
        .unwrap());
        bytes(&words.map(f32::from_bits))
    }
}
