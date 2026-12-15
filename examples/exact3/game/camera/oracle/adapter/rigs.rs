use crate::{driver::*, pack::*};
use exact_game_core::*;
use exact_game_math::{Quat, Vec2, Vec3};
use std::sync::{Arc, Mutex};

macro_rules! leaf {
    ($ty:ty) => {
        impl Rig for $ty {
            fn step(&mut self, w: &Read, t: &RigTick) -> Shot {
                self.run(1, w, t, None).unwrap()
            }
            fn reframe(&self, w: &Read, t: &RigTick) -> Option<Camera> {
                self.run(2, w, t, None).map(|s| s.camera)
            }
            fn reframe_shot(&self, w: &Read, t: &RigTick, p: Shot) -> Shot {
                self.run(3, w, t, Some(p)).unwrap_or(p)
            }
            fn cut(&mut self) {
                self.m.run(4, None, None, |_, _, _, _| unreachable!());
            }
            fn clone_rig(&self) -> Box<dyn Rig> {
                Box::new(self.clone())
            }
        }
    };
}
pub(crate) use leaf;
macro_rules! seed {
    () => {
        #[cfg(debug_assertions)]
        pub fn seeded(mut self, f: crate::CameraFault) -> Self {
            self.m.set(8, &[f as u32 + 1]);
            self
        }
    };
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: Vec2,
    pub max: Vec2,
}
impl Bounds {
    fn args(self) -> [u32; 4] {
        [self.min.x, self.min.y, self.max.x, self.max.y].map(f32::to_bits)
    }
    pub fn new(min: Vec2, max: Vec2) -> Self {
        let b = Self { min, max };
        Machine::from_words([0; 200]).set(7, &b.args());
        b
    }
}
#[derive(Clone)]
pub struct Follow {
    m: Machine,
    target: Entity,
}
impl Follow {
    pub fn new(target: Entity, l: Lens) -> Self {
        Self {
            m: Machine::lens(1, l),
            target,
        }
    }
    pub fn offset(mut self, p: Vec3) -> Self {
        self.m.set(10, &v(p));
        self
    }
    pub fn rotation(mut self, r: Quat) -> Self {
        self.m.set(12, &q(r));
        self
    }
    pub fn look_from(mut self, p: Vec3, up: Vec3) -> Self {
        self.m.set(11, &[v(p), v(up)].concat());
        self
    }
    pub fn dead_zone(mut self, p: Vec2) -> Self {
        self.m.set(13, &[p.x, p.y].map(f32::to_bits));
        self
    }
    pub fn half_life(mut self, x: f32) -> Self {
        self.m.set(14, &[x.to_bits()]);
        self
    }
    pub fn look_ahead(mut self, x: f32, y: f32) -> Self {
        self.m.set(15, &[x, y].map(f32::to_bits));
        self
    }
    pub fn bounds(mut self, b: Bounds) -> Self {
        self.m.set(16, &b.args());
        self
    }
    seed!();
    fn run(&self, op: u32, w: &Read, t: &RigTick, p: Option<Shot>) -> Option<Shot> {
        self.m.run(op, Some((w, t)), p, |req, _, a, _| {
            assert_eq!(req, 10);
            target(w, self.target, a)
        })
    }
}
leaf!(Follow);

pub trait Clearance: Send + 'static {
    fn clear(&self, w: &Read, from: Vec3, to: Vec3) -> f32;
    fn clone_clearance(&self) -> Box<dyn Clearance>;
}
impl<F: Fn(&Read, Vec3, Vec3) -> f32 + Clone + Send + 'static> Clearance for F {
    fn clear(&self, w: &Read, from: Vec3, to: Vec3) -> f32 {
        self(w, from, to)
    }
    fn clone_clearance(&self) -> Box<dyn Clearance> {
        Box::new(self.clone())
    }
}
impl Clone for Box<dyn Clearance> {
    fn clone(&self) -> Self {
        (**self).clone_clearance()
    }
}
#[derive(Clone)]
enum Sweep {
    Single(Box<dyn Clearance>),
    Shared(Arc<Mutex<Box<dyn Clearance>>>),
}
#[derive(Clone)]
pub struct Orbit {
    m: Machine,
    target: Entity,
    aim: Arc<dyn Fn(&Read, Entity) -> Option<(f32, f32)> + Send + Sync>,
    sweep: Option<Sweep>,
}
impl Orbit {
    pub fn new<C: Saved + Stored>(target: Entity, l: Lens, read: fn(&C) -> (f32, f32)) -> Self {
        Self {
            m: Machine::lens(2, l),
            target,
            aim: Arc::new(move |w, e| w.get::<C>(e).map(|c| read(&c))),
            sweep: None,
        }
    }
    pub fn pivot_offset(mut self, p: Vec3) -> Self {
        self.m.set(10, &v(p));
        self
    }
    pub fn distance(mut self, x: f32) -> Self {
        self.m.set(17, &[x.to_bits()]);
        self
    }
    pub fn aim_half_life(mut self, x: f32) -> Self {
        self.m.set(14, &[x.to_bits()]);
        self
    }
    pub fn pitch_limits(mut self, x: f32, y: f32) -> Self {
        self.m.set(18, &[x, y].map(f32::to_bits));
        self
    }
    pub fn distance_half_lives(mut self, x: f32, y: f32) -> Self {
        self.m.set(20, &[x, y].map(f32::to_bits));
        self
    }
    fn share(&mut self, req: u32) {
        if req == 24 {
            if let Some(Sweep::Single(c)) = self.sweep.take() {
                self.sweep = Some(Sweep::Shared(Arc::new(Mutex::new(c))))
            }
        }
    }
    pub fn clearance(mut self, c: impl Clearance) -> Self {
        self.sweep = Some(Sweep::Single(Box::new(c)));
        let req = self.m.set(19, &[]);
        self.share(req);
        self
    }
    #[cfg(debug_assertions)]
    pub fn seeded(mut self, f: crate::CameraFault) -> Self {
        let req = self.m.set(8, &[f as u32 + 1]);
        self.share(req);
        self
    }
    fn run(&self, op: u32, w: &Read, t: &RigTick, p: Option<Shot>) -> Option<Shot> {
        self.m.run(op, Some((w, t)), p, |req, s, a, _| match req {
            10 => target(w, self.target, a),
            11 => {
                let aim = (self.aim)(w, self.target);
                a[15] = aim.is_some() as u32;
                if let Some((x, y)) = aim {
                    a[16..18].copy_from_slice(&[x, y].map(f32::to_bits));
                }
            }
            12 => {
                let from = vec3(&s[91..]);
                let to = vec3(&s[177..]);
                a[16] = match self.sweep.as_ref().unwrap() {
                    Sweep::Single(c) => c.clear(w, from, to),
                    Sweep::Shared(c) => c.lock().unwrap().clear(w, from, to),
                }
                .to_bits()
            }
            _ => unreachable!(),
        })
    }
}
leaf!(Orbit);

type Trauma = Arc<dyn Fn(&Read, &mut Args, &mut Vec<u32>) + Send + Sync>;
#[derive(Clone)]
pub struct Shake<R: Rig> {
    m: Machine,
    kids: Vec<Child<R>>,
    read: Trauma,
}
impl<R: Rig> Shake<R> {
    pub fn new<C: Saved + Stored>(inner: R, src: Entity, read: fn(&C) -> f32, seed: u64) -> Self {
        let [lo, hi] = wide(seed);
        Self {
            m: Machine::new(&[4, lo, hi, 0]),
            kids: vec![Child::new(inner)],
            read: Arc::new(move |w, a, _| {
                let c = w.get::<C>(src);
                a[15] = c.is_some() as u32;
                if let Some(c) = c {
                    a[16] = read(&c).to_bits()
                }
            }),
        }
    }
    pub fn max<C: Saved + Stored>(inner: R, read: fn(&C) -> f32, seed: u64) -> Self {
        let [lo, hi] = wide(seed);
        Self {
            m: Machine::new(&[4, lo, hi, 1]),
            kids: vec![Child::new(inner)],
            read: Arc::new(move |w, _, v| {
                let mut batch = Batch::default();
                w.query::<&C>()
                    .for_each(|c| batch.append(&[read(c).to_bits()]));
                *v = batch.finish();
            }),
        }
    }
    pub fn max_translation(mut self, p: Vec3) -> Self {
        self.m.set(24, &v(p));
        self
    }
    pub fn max_rotation(mut self, p: Vec3) -> Self {
        self.m.set(25, &v(p));
        self
    }
    pub fn frequency(mut self, x: f32) -> Self {
        self.m.set(26, &[x.to_bits()]);
        self
    }
    pub fn inner(&self) -> &R {
        &self.kids[0].rig
    }
    pub fn inner_mut(&mut self) -> &mut R {
        &mut self.kids[0].rig
    }
    seed!();
    fn query(&self, op: u32, w: &Read, t: &RigTick, p: Option<Shot>) -> Option<Shot> {
        self.m.run(op, Some((w, t)), p, |req, s, a, v| {
            if req == 14 {
                (self.read)(w, a, v)
            } else {
                project(&self.kids, req, s, a, w, t)
            }
        })
    }
}
macro_rules! composite {
    () => {
        fn reframe(&self, w: &Read, t: &RigTick) -> Option<Camera> {
            self.query(2, w, t, None).map(|s| s.camera)
        }
        fn reframe_shot(&self, w: &Read, t: &RigTick, p: Shot) -> Shot {
            self.query(3, w, t, Some(p)).unwrap_or(p)
        }
        fn cut(&mut self) {
            self.m.run(4, None, None, |req, s, a, _| {
                children(&mut self.kids, req, s, a, None)
            });
        }
        fn clone_rig(&self) -> Box<dyn Rig> {
            Box::new(self.clone())
        }
    };
}
impl<R: Rig + Clone> Rig for Shake<R> {
    composite!();
    fn step(&mut self, w: &Read, t: &RigTick) -> Shot {
        self.m
            .run(1, Some((w, t)), None, |req, s, a, v| {
                if req == 14 {
                    (self.read)(w, a, v)
                } else {
                    children(&mut self.kids, req, s, a, Some((w, t)))
                }
            })
            .unwrap()
    }
}
type Slots = Vec<Child<Box<dyn Rig>>>;
macro_rules! transition {
    () => {
        seed!();
        pub fn is_blending(&self) -> bool {
            self.m.words.get()[112] != 0
        }
        #[cfg(debug_assertions)]
        pub fn elapse_to(&mut self, x: u32) {
            self.m.set(29, &[x]);
        }
    };
}
#[derive(Clone)]
pub struct Blend {
    m: Machine,
    kids: Slots,
}
impl Blend {
    pub fn of(r: impl Rig) -> Self {
        Self {
            m: Machine::new(&[5]),
            kids: vec![Child::new(Box::new(r))],
        }
    }
    pub fn between(from: impl Rig, to: impl Rig, d: u32, c: Curve) -> Self {
        let mut m = Machine::from_words([0; 200]);
        let req = m.set(5, &[5, d, c as u32, 1]);
        let mut kids: Slots = vec![Child::new(Box::new(to))];
        if req == 30 {
            drop(from);
            kids[0].cut()
        } else {
            kids.push(Child::new(Box::new(from)))
        }
        Self { m, kids }
    }
    fn replace(&mut self, op: u32, next: impl Rig, d: u32, c: Curve) {
        let prior = self.m.words.get();
        let req = self.m.set(op, &[d, c as u32]);
        let mut dest: Child<Box<dyn Rig>> = Child::new(Box::new(next));
        match req {
            20 | 21 => {
                self.kids.clear();
                if req == 21 {
                    dest.cut()
                }
                self.kids.push(dest)
            }
            25 => self.kids.insert(0, dest),
            22 => {
                let old = Self {
                    m: Machine::from_words(prior),
                    kids: std::mem::take(&mut self.kids),
                };
                let mut cache = Machine::from_words(prior);
                cache.set(33, &[]);
                self.kids = vec![dest, Child::retained(Box::new(old), cache)]
            }
            _ => unreachable!(),
        }
    }
    pub fn blend_to(&mut self, next: impl Rig, d: u32, c: Curve) {
        self.replace(27, next, d, c)
    }
    pub fn cut_to(&mut self, next: impl Rig) {
        self.replace(28, next, 0, Curve::Linear)
    }
    transition!();
    fn query(&self, op: u32, w: &Read, t: &RigTick, p: Option<Shot>) -> Option<Shot> {
        self.m.run(op, Some((w, t)), p, |req, s, a, _| {
            project(&self.kids, req, s, a, w, t)
        })
    }
}
impl Rig for Blend {
    composite!();
    fn step(&mut self, w: &Read, t: &RigTick) -> Shot {
        self.m
            .run(1, Some((w, t)), None, |req, s, a, _| {
                children(&mut self.kids, req, s, a, Some((w, t)))
            })
            .unwrap()
    }
}

#[derive(Clone)]
pub struct Director {
    m: Machine,
    kids: Slots,
    choose: fn(&Read) -> usize,
}
impl Director {
    pub fn new(rigs: Vec<Box<dyn Rig>>, choose: fn(&Read) -> usize) -> Self {
        Self {
            m: Machine::new(&[
                6,
                u32::try_from(rigs.len()).expect("camera director exceeds the ABI rig limit"),
            ]),
            kids: rigs.into_iter().map(Child::new).collect(),
            choose,
        }
    }
    pub fn blend(mut self, d: u32, c: Curve) -> Self {
        self.m.set(30, &[d, c as u32]);
        self
    }
    pub fn cut_on_switch(mut self) -> Self {
        self.m.set(31, &[]);
        self
    }
    pub fn live(&self) -> Option<usize> {
        let s = self.m.words.get();
        (s[72] != 0).then_some(s[111] as usize)
    }
    #[cfg(debug_assertions)]
    pub fn blend_nodes(&self) -> usize {
        self.m.words.get()[140] as usize
    }
    pub fn rig_mut(&mut self, i: usize) -> Option<&mut Box<dyn Rig>> {
        let status = self.m.set(32, &wide(i as u64));
        (status == 0).then(|| &mut self.kids[i].rig)
    }
    transition!();
    fn query(&self, op: u32, w: &Read, t: &RigTick, p: Option<Shot>) -> Option<Shot> {
        self.m.run(op, Some((w, t)), p, |req, s, a, _| {
            if req == 15 {
                a[16..18].copy_from_slice(&wide((self.choose)(w) as u64))
            } else {
                project(&self.kids, req, s, a, w, t)
            }
        })
    }
}
impl Rig for Director {
    composite!();
    fn step(&mut self, w: &Read, t: &RigTick) -> Shot {
        self.m
            .run(1, Some((w, t)), None, |req, s, a, _| {
                if req == 15 {
                    a[16..18].copy_from_slice(&wide((self.choose)(w) as u64))
                } else {
                    children(&mut self.kids, req, s, a, Some((w, t)))
                }
            })
            .unwrap()
    }
}
