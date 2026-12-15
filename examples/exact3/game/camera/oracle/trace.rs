// The observer records the public boundary of a test. It wraps either
// the pinned crate or its K-backed replacement without changing the caller.
#![allow(dead_code)]
extern crate camera_subject as subject;
mod pack;
use exact_game_core::math::*;
use exact_game_core::*;
pub use exact_game_core::{Rig, RigTick, Shot};
use std::cell::RefCell;
use std::io::{BufWriter, Write};
pub use subject::{Bounds, CameraFault, Clearance};

thread_local! {
    static FILE:RefCell<BufWriter<std::fs::File>>=RefCell::new({
        let root=std::env::var("TRACE").unwrap();
        let name=std::thread::current().name().unwrap_or("worker").to_owned();
        BufWriter::new(std::fs::File::create(format!("{root}/{name}")).unwrap())
    });
}
fn output(op: u32, s: Shot) {
    let mut bits = pack::shot(s);
    for x in &mut bits[..15] {
        if f32::from_bits(*x).is_nan() {
            *x = 0x7fc00000;
        }
    }
    save(op, &bits)
}
fn save(op: u32, words: &[u32]) {
    FILE.with_borrow_mut(|file| {
        for x in [op, u32::try_from(words.len()).unwrap()]
            .iter()
            .chain(words)
        {
            file.write_all(&x.to_le_bytes()).unwrap()
        }
    })
}
fn input(op: u32, t: &RigTick) {
    let r = t.safe;
    save(
        op,
        &[
            t.tick.0 as u32,
            (t.tick.0 >> 32) as u32,
            t.settings.reduced_motion as u32,
            t.size.width.to_bits(),
            t.size.height.to_bits(),
            r.x.to_bits(),
            r.y.to_bits(),
            r.width.to_bits(),
            r.height.to_bits(),
        ],
    )
}
pub fn safe_rect(s: Size, i: Insets) -> Rect {
    save(
        5,
        &[s.width, s.height, i.top, i.right, i.bottom, i.left].map(f32::to_bits),
    );
    let r = subject::safe_rect(s, i);
    save(6, &[r.x, r.y, r.width, r.height].map(f32::to_bits));
    r
}
pub fn look_rotation(d: Vec3, up: Vec3) -> Quat {
    save(7, &[pack::v(d), pack::v(up)].concat());
    let q = subject::look_rotation(d, up);
    save(8, &pack::q(q));
    q
}
#[derive(Clone)]
pub struct Observe<T>(T);
impl<T> std::ops::Deref for Observe<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
impl<T> std::ops::DerefMut for Observe<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}
impl<T: Rig + Clone> Rig for Observe<T> {
    fn step(&mut self, w: &Read, t: &RigTick) -> Shot {
        input(1, t);
        let s = self.0.step(w, t);
        output(10, s);
        s
    }
    fn reframe(&self, w: &Read, t: &RigTick) -> Option<Camera> {
        input(2, t);
        let c = self.0.reframe(w, t);
        match c {
            Some(camera) => output(11, Shot::new(camera, false, false)),
            None => save(11, &[]),
        }
        c
    }
    fn reframe_shot(&self, w: &Read, t: &RigTick, previous: Shot) -> Shot {
        input(3, t);
        save(12, &pack::shot(previous));
        let s = self.0.reframe_shot(w, t, previous);
        output(13, s);
        s
    }
    fn cut(&mut self) {
        save(4, &[]);
        self.0.cut()
    }
    fn clone_rig(&self) -> Box<dyn Rig> {
        Box::new(self.clone())
    }
}

pub type Follow = Observe<subject::Follow>;
pub type Orbit = Observe<subject::Orbit>;
pub type Frame = Observe<subject::Frame>;
pub type Shake<R> = Observe<subject::Shake<R>>;
pub type Blend = Observe<subject::Blend>;
pub type Director = Observe<subject::Director>;
macro_rules! seeded {
    () => {
        pub fn seeded(self, f: CameraFault) -> Self {
            save(20, &[f as u32]);
            Self(self.0.seeded(f))
        }
    };
}
impl Follow {
    seeded!();
    pub fn new(target: Entity, l: Lens) -> Self {
        save(21, &pack::lens(l));
        Self(subject::Follow::new(target, l))
    }
    pub fn offset(self, p: Vec3) -> Self {
        save(22, &pack::v(p));
        Self(self.0.offset(p))
    }
    pub fn rotation(self, q: Quat) -> Self {
        save(23, &pack::q(q));
        Self(self.0.rotation(q))
    }
    pub fn look_from(self, p: Vec3, u: Vec3) -> Self {
        save(24, &[pack::v(p), pack::v(u)].concat());
        Self(self.0.look_from(p, u))
    }
    pub fn dead_zone(self, d: Vec2) -> Self {
        save(25, &[d.x, d.y].map(f32::to_bits));
        Self(self.0.dead_zone(d))
    }
    pub fn half_life(self, h: f32) -> Self {
        save(26, &[h.to_bits()]);
        Self(self.0.half_life(h))
    }
    pub fn look_ahead(self, x: f32, y: f32) -> Self {
        save(27, &[x, y].map(f32::to_bits));
        Self(self.0.look_ahead(x, y))
    }
    pub fn bounds(self, b: Bounds) -> Self {
        save(28, &[b.min.x, b.min.y, b.max.x, b.max.y].map(f32::to_bits));
        Self(self.0.bounds(b))
    }
}
impl Orbit {
    seeded!();
    pub fn new<C: Stored + Saved>(e: Entity, l: Lens, r: fn(&C) -> (f32, f32)) -> Self {
        save(30, &pack::lens(l));
        Self(subject::Orbit::new(e, l, r))
    }
    pub fn pivot_offset(self, p: Vec3) -> Self {
        save(31, &pack::v(p));
        Self(self.0.pivot_offset(p))
    }
    pub fn distance(self, x: f32) -> Self {
        save(32, &[x.to_bits()]);
        Self(self.0.distance(x))
    }
    pub fn aim_half_life(self, h: f32) -> Self {
        save(33, &[h.to_bits()]);
        Self(self.0.aim_half_life(h))
    }
    pub fn pitch_limits(self, x: f32, y: f32) -> Self {
        save(34, &[x, y].map(f32::to_bits));
        Self(self.0.pitch_limits(x, y))
    }
    pub fn clearance(self, c: impl Clearance) -> Self {
        save(35, &[]);
        Self(self.0.clearance(c))
    }
    pub fn distance_half_lives(self, x: f32, y: f32) -> Self {
        save(36, &[x, y].map(f32::to_bits));
        Self(self.0.distance_half_lives(x, y))
    }
}
impl Frame {
    seeded!();
    pub fn new<C: Stored>(l: Lens) -> Self {
        save(40, &pack::lens(l));
        Self(subject::Frame::new::<C>(l))
    }
    pub fn rotation(self, q: Quat) -> Self {
        save(41, &pack::q(q));
        Self(self.0.rotation(q))
    }
    pub fn margin(self, x: f32) -> Self {
        save(42, &[x.to_bits()]);
        Self(self.0.margin(x))
    }
    pub fn limits(self, x: f32, y: f32) -> Self {
        save(43, &[x, y].map(f32::to_bits));
        Self(self.0.limits(x, y))
    }
    pub fn half_life(self, h: f32) -> Self {
        save(44, &[h.to_bits()]);
        Self(self.0.half_life(h))
    }
    pub fn outside_count(&self) -> usize {
        let n = self.0.outside_count();
        save(45, &[u32::try_from(n).unwrap()]);
        n
    }
    pub fn targets_read(&self) -> u64 {
        let n = self.0.targets_read();
        save(46, &[n as u32, (n >> 32) as u32]);
        n
    }
}
impl<R: Rig> Shake<R> {
    seeded!();
    pub fn new<C: Saved + Stored>(r: R, e: Entity, f: fn(&C) -> f32, seed: u64) -> Self {
        save(50, &[seed as u32, (seed >> 32) as u32]);
        Self(subject::Shake::new(r, e, f, seed))
    }
    pub fn max<C: Saved + Stored>(r: R, f: fn(&C) -> f32, seed: u64) -> Self {
        save(51, &[seed as u32, (seed >> 32) as u32]);
        Self(subject::Shake::max(r, f, seed))
    }
    pub fn max_translation(self, v: Vec3) -> Self {
        save(52, &pack::v(v));
        Self(self.0.max_translation(v))
    }
    pub fn max_rotation(self, v: Vec3) -> Self {
        save(53, &pack::v(v));
        Self(self.0.max_rotation(v))
    }
    pub fn frequency(self, x: f32) -> Self {
        save(54, &[x.to_bits()]);
        Self(self.0.frequency(x))
    }
}
impl Blend {
    seeded!();
    pub fn of(r: impl Rig) -> Self {
        save(60, &[]);
        Self(subject::Blend::of(r))
    }
    pub fn between(a: impl Rig, b: impl Rig, d: u32, c: Curve) -> Self {
        save(61, &[d, c as u32]);
        Self(subject::Blend::between(a, b, d, c))
    }
    pub fn blend_to(&mut self, b: impl Rig, d: u32, c: Curve) {
        save(62, &[d, c as u32]);
        self.0.blend_to(b, d, c)
    }
    pub fn cut_to(&mut self, b: impl Rig) {
        save(63, &[]);
        self.0.cut_to(b)
    }
}
impl Director {
    seeded!();
    pub fn new(r: Vec<Box<dyn Rig>>, f: fn(&Read) -> usize) -> Self {
        save(70, &[u32::try_from(r.len()).unwrap()]);
        Self(subject::Director::new(r, f))
    }
    pub fn blend(self, d: u32, c: Curve) -> Self {
        save(71, &[d, c as u32]);
        Self(self.0.blend(d, c))
    }
    pub fn cut_on_switch(self) -> Self {
        save(72, &[]);
        Self(self.0.cut_on_switch())
    }
}
