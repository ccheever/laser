use crate::{abi, ct, fields::*, refusal::error, Compiled, Id, Refusal, Ring, Table, Tick};
use exact_game_core::math::{Pose, Vec3};
use exact_game_core::{components, Owner};

/// One complete generation; `until` excludes births at that tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Generation {
    pub effect: Id,
    pub burst: bool,
    pub since: Tick,
    pub phase: u8,
    pub until: Option<Tick>,
    pub seed: Option<u32>,
    pub density: f32,
    pub extent: f32,
    pub scale: f32,
    pub tint: [u8; 4],
    pub layer: i32,
    pub key: i32,
    pub order_y: bool,
}
impl Generation {
    pub fn density_word(&self) -> Result<u32, Refusal> {
        match abi::fx_density(self.density).unwrap() {
            u32::MAX => Err(error(17, "look")),
            x => Ok(x),
        }
    }
    pub fn seed_word(&self, o: &Owner) -> u32 {
        let (a, b, k) = owner(o);
        abi::fx_seed(&generation(self, None), a, b, k).unwrap()
    }
    pub fn payload(&self, o: &Owner, ring: Option<(u32, u32)>) -> Result<[u8; 96], Refusal> {
        let (a, b, k) = owner(o);
        let mut bytes = [0; 96];
        match abi::fx_look(&generation(self, ring), a, b, k, &mut bytes).unwrap() {
            0 => Ok(bytes),
            s => Err(error(s, "look")),
        }
    }
    pub fn deadline(&self, table: &Table) -> Result<Tick, Refusal> {
        Ok(Tick(
            abi::fx_deadline(&generation(self, None), table.effect(self.effect)?.longest).unwrap(),
        ))
    }
}
/// One emitter and at most one complete earlier generation. No particle is simulation state.
#[derive(Clone, Debug, PartialEq)]
pub struct Emit {
    pub now: Generation,
    pub earlier: Option<Generation>,
}
impl Emit {
    const fn new(id: Id, burst: bool) -> Self {
        let mut raw = [0; 19];
        assert!(ct::fx_emit(id.0, burst, &mut raw));
        Self {
            now: unpack(raw),
            earlier: None,
        }
    }
    pub const fn stream(id: Id) -> Self {
        Self::new(id, false)
    }
    pub const fn burst(id: Id) -> Self {
        Self::new(id, true)
    }
    pub const fn at(mut self, tick: Tick) -> Self {
        self.now.since = tick;
        self
    }
    pub const fn since(self, tick: Tick) -> Self {
        self.at(tick)
    }
    pub const fn until(mut self, tick: Tick) -> Self {
        self.now.until = Some(tick);
        self
    }
    pub const fn seed(mut self, seed: u32) -> Self {
        self.now.seed = Some(seed);
        self
    }
    pub const fn earlier(mut self, earlier: Self) -> Self {
        let mut prev = [0; 19];
        assert!(ct::fx_earlier(&generation(&earlier.now, None), &mut prev));
        self.earlier = Some(unpack(prev));
        self
    }
    pub const fn phase(mut self, phase: u8) -> Self {
        self.now.phase = phase;
        self
    }
    pub const fn density(mut self, density: f32) -> Self {
        self.now.density = density;
        self
    }
    pub const fn extent(mut self, extent: f32) -> Self {
        self.now.extent = extent;
        self
    }
    pub const fn scale(mut self, scale: f32) -> Self {
        self.now.scale = scale;
        self
    }
    pub const fn tint(mut self, tint: [u8; 4]) -> Self {
        self.now.tint = tint;
        self
    }
    pub const fn layer(mut self, layer: i32) -> Self {
        self.now.layer = layer;
        self
    }
    pub const fn key(mut self, key: i32) -> Self {
        self.now.key = key;
        self
    }
    pub const fn order_y(mut self) -> Self {
        self.now.order_y = true;
        self
    }
}
/// A trail declaration. Its points and deadline belong to presentation history.
#[derive(Clone, Debug, PartialEq)]
pub struct Trail {
    pub effect: Id,
    pub layer: i32,
    pub key: i32,
}
impl Trail {
    pub const fn of(effect: Id) -> Self {
        Self {
            effect,
            layer: 0,
            key: 0,
        }
    }
    pub fn payload(&self) -> [u8; 48] {
        let mut dst = [0; 48];
        assert!(
            abi::fx_trail(self.effect.0, self.layer as u32, self.key as u32, &mut dst).unwrap()
        );
        dst
    }
}
components! { looks: [Emit, Trail], }
/// Hostless report. A CPU upload of these numeric fields is 64 bytes a particle.
#[derive(Clone, Debug, PartialEq)]
pub struct Particle {
    pub slot: u32,
    pub birth: Tick,
    pub phase: u8,
    pub generation: u32,
    pub position: Vec3,
    pub velocity: Vec3,
    pub size: f32,
    pub colour: [u8; 4],
    pub frame: u32,
    pub spin: f32,
    pub stretch: f32,
}
/// Displayed tick and sub-tick byte. The renderer subtracts its one-tick presentation lag.
#[derive(Clone, Copy, Debug)]
pub struct Time {
    pub tick: Tick,
    pub phase: u8,
}
/// Immutable inputs to deriving one generation, in two or three dimensions.
pub struct Particles<'a> {
    pub effect: &'a Compiled,
    pub look: &'a Generation,
    pub owner: &'a Owner,
    pub pose: Pose,
    pub ring: Option<&'a Ring>,
    pub dimensions: u32,
}
impl Particles<'_> {
    /// Derives one slot, or nothing before birth, after death or when density refuses it.
    pub fn at(&self, slot: u32, time: Time) -> Result<Option<Particle>, Refusal> {
        let (a, b, k) = owner(self.owner);
        let mut w = [0; 16];
        let h = self.ring.map_or(&[][..], Ring::image);
        let status = abi::fx_particle(
            &fields(self.effect.effect),
            &metadata(self.effect),
            &generation(self.look, None),
            a,
            b,
            k,
            &pose(self.pose),
            h,
            self.dimensions,
            slot,
            time.tick.0,
            time.phase.into(),
            &mut w,
        )
        .unwrap();
        let f = f32::from_bits;
        match status {
            0 => Ok(None),
            1 => Ok(Some(Particle {
                slot: w[0],
                birth: Tick(pair(&w, 1)),
                phase: w[3] as u8,
                generation: w[4],
                position: vector(&w[5..]),
                velocity: vector(&w[8..]),
                size: f(w[11]),
                colour: w[12].to_le_bytes(),
                frame: w[13],
                spin: f(w[14]),
                stretch: f(w[15]),
            })),
            17 => Err(error(17, "look")),
            s => Err(error(s, self.effect.name)),
        }
    }
}
