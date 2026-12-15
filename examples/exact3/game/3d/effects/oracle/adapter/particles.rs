// The enum spelling and trait methods here are the Rust call surface.
// K owns builder edits, validation, payloads and all renderer decisions.
use g3_native as k;

impl Default for ParticleShape {
    fn default() -> Self {
        shape(k::g3_particle_shape(0).unwrap().tag)
    }
}
impl Default for ParticleBlend {
    fn default() -> Self {
        blend(k::g3_particle_blend(0).unwrap().tag)
    }
}
impl Default for SpawnShape {
    fn default() -> Self {
        volume(k::g3_particle_spawn(0, 0, 0, 0).unwrap())
    }
}
fn shape(t: u32) -> ParticleShape {
    use ParticleShape::*;
    [SoftDisc, Droplet, Streak, Sparkle][t as usize]
}
fn blend(t: u32) -> ParticleBlend {
    [ParticleBlend::Alpha, ParticleBlend::Additive][t as usize]
}
fn volume(s: k::G3SpawnShape) -> SpawnShape {
    let [x, y, z] = [s.x, s.y, s.z].map(f32::from_bits);
    [
        SpawnShape::Point,
        SpawnShape::Box(Vec3::new(x, y, z)),
        SpawnShape::Sphere(x),
        SpawnShape::Cone(x),
    ][s.tag as usize]
}
fn spawn(s: SpawnShape) -> k::G3SpawnShape {
    let (tag, v) = match s {
        SpawnShape::Point => (0, Vec3::ZERO),
        SpawnShape::Box(v) => (1, v),
        SpawnShape::Sphere(x) => (2, Vec3::new(x, 0., 0.)),
        SpawnShape::Cone(x) => (3, Vec3::new(x, 0., 0.)),
    };
    k::g3_particle_spawn(tag, v.x.to_bits(), v.y.to_bits(), v.z.to_bits()).unwrap()
}
fn bits(v: Vec3) -> [u32; 3] {
    [v.x, v.y, v.z].map(f32::to_bits)
}
fn emitter(e: &Emitter3D) -> k::G3Emitter3D {
    let [vx, vy, vz] = bits(e.velocity);
    let [ax, ay, az] = bits(e.accel);
    let [start_r, start_g, start_b, start_a] = e.colour_start.map(f32::to_bits);
    let [end_r, end_g, end_b, end_a] = e.colour_end.map(f32::to_bits);
    k::G3Emitter3D {
        count: e.count,
        start_tick: e.start_tick,
        seed: e.seed,
        tick_hz: e.tick_hz.to_bits(),
        life_min: e.life[0].to_bits(),
        life_max: e.life[1].to_bits(),
        spawn: spawn(e.spawn).tag,
        vx,
        vy,
        vz,
        velocity_spread: e.velocity_spread.to_bits(),
        ax,
        ay,
        az,
        drag: e.drag.to_bits(),
        turbulence: e.turbulence.to_bits(),
        start_r,
        start_g,
        start_b,
        start_a,
        end_r,
        end_g,
        end_b,
        end_a,
        size_start: e.size[0].to_bits(),
        size_end: e.size[1].to_bits(),
        stretch: e.stretch.to_bits(),
        shape: e.shape as u32,
        blend: e.blend as u32,
        looping: e.looping as u8,
        world_space: e.world_space as u8,
        fade_in: e.fade_in as u8,
    }
}
fn unpack(e: k::G3Emitter3D, v: k::G3SpawnShape) -> Emitter3D {
    let f = f32::from_bits;
    Emitter3D {
        count: e.count,
        start_tick: e.start_tick,
        seed: e.seed,
        tick_hz: f(e.tick_hz),
        life: [e.life_min, e.life_max].map(f),
        spawn: volume(k::G3SpawnShape { tag: e.spawn, ..v }),
        velocity: Vec3::new(f(e.vx), f(e.vy), f(e.vz)),
        velocity_spread: f(e.velocity_spread),
        accel: Vec3::new(f(e.ax), f(e.ay), f(e.az)),
        drag: f(e.drag),
        turbulence: f(e.turbulence),
        colour_start: [e.start_r, e.start_g, e.start_b, e.start_a].map(f),
        colour_end: [e.end_r, e.end_g, e.end_b, e.end_a].map(f),
        size: [e.size_start, e.size_end].map(f),
        stretch: f(e.stretch),
        shape: shape(e.shape),
        blend: blend(e.blend),
        looping: e.looping != 0,
        world_space: e.world_space != 0,
        fade_in: e.fade_in != 0,
    }
}
impl Emitter3D {
    pub fn burst(count: u32, start_tick: u64, seed: u32) -> Self {
        unpack(
            k::g3_emitter_burst(count, start_tick, seed).unwrap(),
            Default::default(),
        )
    }
    pub fn stream(count: u32, seed: u32) -> Self {
        unpack(
            k::g3_emitter_stream(count, seed).unwrap(),
            Default::default(),
        )
    }
    fn edit(self, op: u32, args: &[u32]) -> Self {
        unpack(
            k::g3_emitter_edit(&emitter(&self), op, args).unwrap(),
            spawn(self.spawn),
        )
    }
    pub fn life(self, min_s: f32, max_s: f32) -> Self {
        self.edit(0, &[min_s.to_bits(), max_s.to_bits()])
    }
    pub fn spawn(self, s: SpawnShape) -> Self {
        let v = spawn(s);
        unpack(k::g3_emitter_edit(&emitter(&self), 1, &[v.tag]).unwrap(), v)
    }
    pub fn velocity(self, v: Vec3, spread: f32) -> Self {
        let [x, y, z] = bits(v);
        self.edit(2, &[x, y, z, spread.to_bits()])
    }
    pub fn accel(self, a: Vec3) -> Self {
        self.edit(3, &bits(a))
    }
    pub fn drag(self, d: f32) -> Self {
        self.edit(4, &[d.to_bits()])
    }
    pub fn turbulence(self, t: f32) -> Self {
        self.edit(5, &[t.to_bits()])
    }
    pub fn colour(self, start: [f32; 4], end: [f32; 4]) -> Self {
        let [r, g, b, a] = start;
        let [u, v, w, t] = end;
        self.edit(6, &[r, g, b, a, u, v, w, t].map(f32::to_bits))
    }
    pub fn size(self, start: f32, end: f32) -> Self {
        self.edit(7, &[start.to_bits(), end.to_bits()])
    }
    pub fn stretch(self, t: f32) -> Self {
        self.edit(8, &[t.to_bits()])
    }
    pub fn shape(self, t: ParticleShape) -> Self {
        self.edit(9, &[t as u32])
    }
    pub fn blend(self, t: ParticleBlend) -> Self {
        self.edit(10, &[t as u32])
    }
    pub fn world_space(self, b: bool) -> Self {
        self.edit(11, &[b as u32])
    }
    pub fn tick_hz(self, hz: f32) -> Self {
        self.edit(12, &[hz.to_bits()])
    }
}

pub struct Particles3D {
    _session: k::G3Particles3D,
    pipelines: Option<[PipelineId; 3]>,
    dummy: Option<exact_game_render_core::GeometryId>,
    bank: Vec<u32>,
    pool: Vec<u8>,
    loans: Vec<PayloadId>,
}
impl Default for Particles3D {
    fn default() -> Self {
        Self {
            _session: k::g3_particles_3d_new(0, 1).unwrap(),
            pipelines: None,
            dummy: None,
            bank: vec![0; 4],
            pool: Vec::new(),
            loans: Vec::new(),
        }
    }
}
impl Particles3D {
    pub fn new() -> Self {
        Self::default()
    }
}
fn keep_key(key: u64, _pose: &Pose) -> u64 {
    k::g3_particles_3d_key(key).unwrap()
}
fn validate(e: &Emitter3D, p: Vec3) {
    let [x, y, z] = bits(p);
    let code = k::g3_emitter_check(&emitter(e), spawn(e.spawn), x, y, z).unwrap();
    let [min, max] = e.life;
    let hz = e.tick_hz;
    let eff_life = f32::from_bits(code.completed as u32);
    let eff_hz = f32::from_bits(code.remaining as u32);
    const WEB_DELIVERY: bool = cfg!(all(target_arch = "wasm32", not(debug_assertions)));
    match code.status{
        0=>(),
        1=>panic!("A-particle-emitter: emitter origin must be finite"),
        2=>panic!("A-particle-emitter: SpawnShape::Box half-extents must be finite and non-negative"),
        3=>panic!("A-particle-emitter: spawn radius must be finite and non-negative"),
        4=>panic!("A-particle-emitter: kinematics (velocity, spread, accel, drag, turbulence) must be finite"),
        5=>panic!("A-particle-emitter: colour_start and colour_end must be finite"),
        6=>panic!("A-particle-emitter: size and stretch must be finite and non-negative"),
        7 if WEB_DELIVERY=>panic!("A-particle-emitter: life must be finite, non-negative, and ordered"),
        7=>panic!("A-particle-emitter: life [{min}, {max}] must be finite, non-negative, and ordered (life[1] >= life[0])"),
        8 if WEB_DELIVERY=>panic!("A-particle-emitter: tick_hz must be finite and non-negative"),
        8=>panic!("A-particle-emitter: tick_hz {hz} must be finite and non-negative"),
        9 if WEB_DELIVERY=>panic!("A-particle-emitter: effective duration overflowed f32"),
        9=>panic!("A-particle-emitter: effective duration ({eff_life} * {eff_hz}) overflowed f32"),
        _=>unreachable!(),
    }
}

impl Producer for Particles3D {
    fn register(&mut self, r: &mut Registrar<'_>) {
        use exact_game_render_core::VertexFormat::Float32;
        let mut pipelines = [None; 3];
        let mut step = 0;
        loop {
            let q = k::g3_particles_3d_register(step).unwrap();
            match q.op {
                0 => break,
                1 => {
                    r.name(PARTICLE_SYMBOLS[0]);
                }
                2 => {
                    r.look::<Emitter3D>();
                }
                3 => {
                    r.displayed_tick();
                }
                4 => {
                    r.deadline();
                }
                5 => {
                    r.payload(q.count as usize);
                }
                6 => {
                    r.back_to_front();
                }
                7 => {
                    r.pose_order(keep_key);
                }
                8 => {
                    r.shader_part(q.target, &[q.count]);
                }
                9 => {
                    exact_game_render_core::shader_baked_or!(r, WGSL);
                }
                10 => {
                    assert_eq!(q.target, 32);
                    self.dummy = Some(r.geometry(&[Float32], vec![0; q.count as usize], None));
                }
                11 => {
                    let attrs: &[_] = if q.target & 32 != 0 { &[Float32] } else { &[] };
                    let mut p = Pipeline::new(Role::Color, PARTICLE_SYMBOLS[1], attrs);
                    if q.target & 1 != 0 {
                        p = p.procedural();
                    }
                    p = p.fragment(PARTICLE_SYMBOLS[2]);
                    if q.target & 2 != 0 {
                        p = p.blend(Blend::Alpha);
                    }
                    if q.target & 4 != 0 {
                        p = p.blend(Blend::Add);
                    }
                    if q.target & 8 != 0 {
                        p = p.back_to_front();
                    }
                    p = p.depth_write(q.target & 64 != 0);
                    if q.target & 16 != 0 {
                        p = p.linear();
                    }
                    pipelines[q.first as usize] = Some(r.pipeline(p));
                }
                _ => unreachable!(),
            }
            step += 1;
        }
        self.pipelines = Some(pipelines.map(Option::unwrap));
    }
    fn until(&self, view: ViewId) -> Option<Tick> {
        let d = k::g3_particles_3d_until(view.0, &self.bank).unwrap();
        assert_eq!(d.status, 0);
        (d.detail != 0).then_some(Tick(d.completed))
    }
    fn forget_view(&mut self, view: ViewId) {
        loop {
            let slot = k::g3_particles_3d_forget(view.0, &mut self.bank, &mut self.pool).unwrap();
            if slot == 0 {
                break;
            }
            self.loans.swap_remove(slot as usize - 1);
        }
    }
    fn sync(&mut self, changes: &Changes<'_>, out: &mut Records<'_>) {
        // Two passes preserve all-or-nothing validation for the incoming batch.
        for (owner, value) in changes.of::<Emitter3D>() {
            if let Some(e) = value {
                validate(e, changes.pose(owner).translation);
            }
        }
        let view = out.view();
        let mut dst = [0; 40];
        for (owner, value) in changes.of::<Emitter3D>() {
            let key = key(owner);
            let space =
                k::g3_particles_3d_space(self.bank[0], self.bank[1], key.len().try_into().unwrap())
                    .unwrap();
            assert_ne!(space.first, 0);
            self.bank.resize(space.first as usize, 0);
            self.pool.resize(space.count as usize, 0);
            let (e, v, [x, y, z]) = value
                .map(|e| {
                    (
                        emitter(e),
                        spawn(e.spawn),
                        bits(changes.pose(owner).translation),
                    )
                })
                .unwrap_or_default();
            let q = k::g3_particles_3d_sync(
                view.is_some() as u32,
                view.map_or(0, |v| v.0),
                &key,
                value.is_some(),
                &e,
                v,
                x,
                y,
                z,
                &mut self.bank,
                &mut self.pool,
                &mut dst,
            )
            .unwrap();
            let slot = q.first as usize;
            match q.op {
                1 | 2 => {
                    if q.op == 2 {
                        self.loans.swap_remove(slot);
                    }
                    if let Some(rec) = out.remove(owner, 0) {
                        if let Some(p) = rec.payload {
                            out.free_payload(p);
                        }
                    }
                }
                3 | 4 => {
                    let mut bytes = [0u8; 160];
                    for (chunk, w) in bytes.chunks_exact_mut(4).zip(dst) {
                        chunk.copy_from_slice(&w.to_le_bytes());
                    }
                    if q.op == 3 {
                        self.loans.insert(slot, out.payload(&bytes));
                    } else {
                        out.update_payload(self.loans[slot], &bytes);
                    }
                    out.set(
                        owner,
                        0,
                        Draw::new(q.serial)
                            .payload(self.loans[slot])
                            .count(q.count)
                            .ordered_by_pose(q.generation != 0),
                    );
                }
                _ => unreachable!(),
            }
        }
    }
    fn draw(&self, role: Role, pass: &mut Pass<'_>) {
        let ready = self.pipelines.is_some() && self.dummy.is_some();
        for blend in 0..2 {
            let q = k::g3_particles_3d_draw(
                ready,
                role == Role::Color,
                matches!(pass.target(), PassTarget::Linear(..)),
                blend,
                &self.bank,
            )
            .unwrap();
            if q.op != 0 {
                let p = self.pipelines.unwrap();
                pass.draw(
                    Batch::new(p[q.generation as usize], self.dummy.unwrap())
                        .counted(p[q.target as usize], q.count)
                        .keys(q.serial..q.offset),
                );
            }
        }
    }
    fn report(&self, view: &ViewMath, out: &mut Reported<'_>) {
        let mut m = [0; 20];
        m[..16].copy_from_slice(&view.matrix().map(f32::to_bits));
        m[16..].copy_from_slice(&view.viewport());
        out.each(|posed| {
            let mut dst = [0; 6];
            if k::g3_particles_3d_report(&m, &bits(posed.pose.translation), posed.payload, &mut dst)
                .unwrap()
                != 0
            {
                return None;
            }
            let [x0, y0, x1, y1, d, t] = dst;
            Some(
                Placed::new([x0, y0, x1, y1].map(f32::from_bits), f32::from_bits(d))
                    .tint(t.to_le_bytes()),
            )
        });
    }
}
