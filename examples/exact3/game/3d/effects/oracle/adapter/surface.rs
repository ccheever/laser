use g3_native as k;
fn air(a: &Atmosphere) -> k::G3Atmosphere {
    let [wind_x, wind_y, wind_z, wind_w] = a.wind.map(f32::to_bits);
    let [dusk_r, dusk_g, dusk_b] = a.dusk_colour.map(f32::to_bits);
    let [fog_x, fog_y, fog_z] = a.linear_fog.map(f32::to_bits);
    let [rim_r, rim_g, rim_b] = a.rim_colour.map(f32::to_bits);
    let [clouds_x, clouds_y, clouds_z, clouds_w] = a.clouds.map(f32::to_bits);
    k::G3Atmosphere {
        wind_x,
        wind_y,
        wind_z,
        wind_w,
        dusk_r,
        dusk_g,
        dusk_b,
        dusk_strength: a.dusk_strength.to_bits(),
        fog_x,
        fog_y,
        fog_z,
        tick_hz: a.tick_hz.to_bits(),
        rim_r,
        rim_g,
        rim_b,
        rim_strength: a.rim_strength.to_bits(),
        clouds_x,
        clouds_y,
        clouds_z,
        clouds_w,
    }
}
impl Default for Atmosphere {
    fn default() -> Self {
        let a = k::g3_atmosphere_default().unwrap();
        Self {
            wind: [a.wind_x, a.wind_y, a.wind_z, a.wind_w].map(f32::from_bits),
            dusk_colour: [a.dusk_r, a.dusk_g, a.dusk_b].map(f32::from_bits),
            dusk_strength: f32::from_bits(a.dusk_strength),
            linear_fog: [a.fog_x, a.fog_y, a.fog_z].map(f32::from_bits),
            tick_hz: f32::from_bits(a.tick_hz),
            rim_colour: [a.rim_r, a.rim_g, a.rim_b].map(f32::from_bits),
            rim_strength: f32::from_bits(a.rim_strength),
            clouds: [a.clouds_x, a.clouds_y, a.clouds_z, a.clouds_w].map(f32::from_bits),
        }
    }
}
impl Default for SurfacePattern {
    fn default() -> Self {
        use SurfacePattern::*;
        [
            None, Stone, Brick, Planks, Shingles, Stucco, Cobble, Grass, Water, TimberX, TimberY,
            TimberZ,
        ][k::g3_surface_pattern(0).unwrap().tag as usize]
    }
}
impl Default for SurfaceEffect {
    fn default() -> Self {
        use SurfaceEffect::*;
        [None, Rainbow, Gold, Shocked][k::g3_surface_effect(0).unwrap().tag as usize]
    }
}
impl GrowTrack {
    pub fn new(start_tick: u64, duration_ticks: u32, from_scale: f32, to_scale: f32) -> Self {
        let g = k::g3_grow_new(
            start_tick,
            duration_ticks,
            from_scale.to_bits(),
            to_scale.to_bits(),
        )
        .unwrap();
        Self {
            start_tick: g.start_tick,
            duration_ticks: g.duration_ticks,
            from_scale: f32::from_bits(g.from_scale),
            to_scale: f32::from_bits(g.to_scale),
        }
    }
    pub fn end_tick(self) -> Tick {
        Tick(
            k::g3_grow_end(&k::G3GrowTrack {
                start_tick: self.start_tick,
                duration_ticks: self.duration_ticks,
                from_scale: self.from_scale.to_bits(),
                to_scale: self.to_scale.to_bits(),
            })
            .unwrap(),
        )
    }
}
fn bytes(words: &[u32]) -> [u8; 128] {
    let mut b = [0; 128];
    for (out, n) in b.chunks_exact_mut(4).zip(words) {
        out.copy_from_slice(&n.to_le_bytes());
    }
    b
}
fn encode(a: &Atmosphere) -> [u8; 128] {
    let mut slots = [0; 32];
    assert!(k::g3_atmosphere_words(&air(a), &mut slots).unwrap());
    bytes(&slots)
}
pub(crate) struct Effects {
    atmo: Option<PayloadId>,
    held: [u32; 35],
    owner: Vec<u8>,
    bank: Vec<u32>,
    pool: Vec<u8>,
    flags: u32,
    pub(crate) timber: bool,
}
impl Default for Effects {
    fn default() -> Self {
        let space = k::g3_effects_space(0, 0, 0, false).unwrap();
        Self {
            atmo: None,
            held: [0; 35],
            owner: vec![],
            bank: vec![0; space.first as usize],
            pool: vec![],
            flags: 0,
            timber: false,
        }
    }
}
impl Effects {
    pub(crate) fn enable_translucency(&mut self) {
        self.flags = k::g3_effects_options(self.flags, 2, true).unwrap();
    }
    pub(crate) fn set_dither_discard(&mut self, enabled: bool) {
        self.flags = k::g3_effects_options(self.flags, 4, !enabled).unwrap();
    }
    fn options(&self) -> u32 {
        k::g3_effects_options(self.flags, 1, self.timber).unwrap()
    }
    pub(crate) fn register(
        &mut self,
        r: &mut Registrar<'_>,
        light: &mut Option<PayloadId>,
        initial_light: &[u8; 128],
    ) {
        for step in 0..9 {
            match k::g3_effects_register(self.options(), step, light.is_some()).unwrap() {
                0 => (),
                1 => r.look::<Atmosphere>(),
                2 => r.displayed_tick(),
                3 => r.deadline(),
                4 => *light = Some(r.payload_record(initial_light)),
                5 => self.atmo = Some(r.payload_record(&encode(&Atmosphere::default()))),
                part @ 12 => r.shader_part(part, &[1, self.atmo.unwrap().index()]),
                part => r.shader_part(part, &[1]),
            }
        }
    }
    #[cfg(not(exact_baked_shaders))]
    pub(crate) fn text(&self, has_models: bool, text: &mut String) {
        let index = self.atmo.expect("effects registered").index();
        let effects = crate::text::shader!("effects.wgsl").as_bytes();
        let timber = crate::text::shader!("timber.wgsl").as_bytes();
        let mut src = std::mem::take(text).into_bytes();
        let mut dst = vec![];
        let size = |n: usize| u32::try_from(n).unwrap();
        let mut cap =
            k::g3_effects_room(size(src.len()), size(effects.len()), size(timber.len()), 0)
                .unwrap();
        for stage in 0..18 {
            loop {
                assert_ne!(cap, 0);
                dst.resize(cap as usize, 0);
                let n = k::g3_effects_text(
                    stage,
                    self.options(),
                    index,
                    has_models,
                    &src,
                    effects,
                    timber,
                    &mut dst,
                )
                .unwrap();
                assert_ne!(n, 0, "lit_vertex world line");
                if n != u32::MAX {
                    dst.truncate(n as usize);
                    std::mem::swap(&mut src, &mut dst);
                    break;
                }
                cap = k::g3_effects_room(0, 0, 0, cap).unwrap();
            }
        }
        *text = String::from_utf8(src).unwrap();
    }
    pub(crate) fn sync(&mut self, changes: &Changes<'_>, out: &mut Records<'_>) {
        let overlay = out.view().is_some();
        for (o, value) in changes.of::<Atmosphere>() {
            let k = key(o);
            self.owner.resize(self.owner.len().max(k.len()), 0);
            let status = k::g3_effects_sync(
                overlay,
                value.is_some() as u32,
                &k,
                &value.map(air).unwrap_or_default(),
                &mut self.held,
                &mut self.owner,
            )
            .unwrap();
            assert_eq!(status, 1);
        }
        let op = if self.atmo.is_some() { 2 } else { 3 };
        match k::g3_effects_sync(
            overlay,
            op,
            &[],
            &Default::default(),
            &mut self.held,
            &mut self.owner,
        )
        .unwrap()
        {
            1 => (),
            2 => out.update_payload(self.atmo.unwrap(), &bytes(&self.held)),
            _ => unreachable!(),
        }
    }
    fn reserve(&mut self, key: &[u8], model: bool) {
        let req = k::g3_effects_space(
            self.bank[0],
            self.bank[1],
            key.len().try_into().unwrap(),
            model,
        )
        .unwrap();
        assert_ne!(req.first, 0);
        self.bank.resize(req.first as usize, 0);
        self.pool.resize(req.count as usize, 0);
    }
    pub(crate) fn sync_models(&mut self, changes: &Changes<'_>, view: Option<ViewId>) {
        for (o, look) in changes.of::<crate::ModelLook>() {
            let key = key(o);
            self.reserve(&key, true);
            let grow = look.and_then(|l| l.grow_end());
            let animated = look.is_some_and(|l| l.animated_surface());
            assert!(k::g3_effects_models(
                view.is_some() as u32,
                view.map_or(0, |v| v.0),
                &key,
                grow.is_some(),
                grow.map_or(0, |t| t.0),
                animated,
                &mut self.bank,
                &mut self.pool
            )
            .unwrap());
        }
    }
    pub(crate) fn note_record(
        &mut self,
        view: Option<ViewId>,
        owner: &Owner,
        part: u32,
        animated: bool,
    ) {
        let key = key(owner);
        self.reserve(&key, false);
        assert!(k::g3_effects_note(
            view.is_some() as u32,
            view.map_or(0, |v| v.0),
            part,
            &key,
            animated,
            &mut self.bank,
            &mut self.pool
        )
        .unwrap());
    }
    pub(crate) fn forget_view(&mut self, view: ViewId) {
        assert!(k::g3_effects_forget(view.0, &mut self.bank, &mut self.pool).unwrap());
    }
    pub(crate) fn until(&self, view: ViewId) -> Option<Tick> {
        let r = k::g3_effects_until(view.0, &self.held, &self.bank).unwrap();
        assert!(r.status <= 1);
        (r.status != 0).then_some(Tick(r.completed))
    }
}
