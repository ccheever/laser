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
    const fn edit(mut self, op: u32, x: u32, y: u32) -> Self {
        let mut g = generation(&self.now, None);
        assert!(ct::fx_generation_edit(&mut g, op, x, y));
        self.now = unpack(g);
        self
    }
    pub const fn at(self, tick: Tick) -> Self {
        self.edit(1, tick.0 as u32, (tick.0 >> 32) as u32)
    }
    pub const fn since(self, tick: Tick) -> Self {
        self.at(tick)
    }
    pub const fn until(self, tick: Tick) -> Self {
        self.edit(2, tick.0 as u32, (tick.0 >> 32) as u32)
    }
    pub const fn seed(self, seed: u32) -> Self {
        self.edit(3, seed, 0)
    }
    pub const fn earlier(mut self, earlier: Self) -> Self {
        let mut prev = [0; 19];
        assert!(ct::fx_earlier(&generation(&earlier.now, None), &mut prev));
        self.earlier = Some(unpack(prev));
        self
    }
    pub const fn phase(self, v: u8) -> Self {
        self.edit(4, v as u32, 0)
    }
    pub const fn density(self, v: f32) -> Self {
        self.edit(5, v.to_bits(), 0)
    }
    pub const fn extent(self, v: f32) -> Self {
        self.edit(6, v.to_bits(), 0)
    }
    pub const fn scale(self, v: f32) -> Self {
        self.edit(7, v.to_bits(), 0)
    }
    pub const fn tint(self, v: [u8; 4]) -> Self {
        self.edit(8, u32::from_le_bytes(v), 0)
    }
    pub const fn layer(self, v: i32) -> Self {
        self.edit(9, v as u32, 0)
    }
    pub const fn key(self, v: i32) -> Self {
        self.edit(10, v as u32, 0)
    }
    pub const fn order_y(self) -> Self {
        self.edit(11, 0, 0)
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
        let mut words = [0; 3];
        assert!(ct::fx_trail_of(effect.0, &mut words));
        Self {
            effect: Id(words[0]),
            layer: words[1] as i32,
            key: words[2] as i32,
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
include!("components.rs");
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
