// Seeded scenarios over random rig trees. The same program is linked to the
// stock crate and to the adapter; their transcripts must be equal byte for
// byte. Floats print as bits, NaN by class. A panic is a result, and the
// scenario continues: what a rig wrote before the panic must match too.
#![allow(dead_code, unused_imports)]
use exact_game_camera::*;
use exact_game_core::math::{Pose, Quat, Vec2, Vec3};
use exact_game_core::*;
use std::fmt::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
#[path = "script.rs"]
mod script;
use script::*;

thread_local!(static DESC: std::cell::RefCell<String> = Default::default());
// A second target that scenarios may despawn, so rigs see absent targets.
thread_local!(static BUDDY: std::cell::Cell<Option<Entity>> = Default::default());
fn target(g: &mut Rng, hero: Entity) -> Entity {
    match BUDDY.with(|b| b.get()) {
        Some(b) if g.chance(25) => b,
        _ => hero,
    }
}
fn note(text: &str) {
    DESC.with(|d| d.borrow_mut().push_str(text));
}
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32
    }
    fn below(&mut self, n: u32) -> u32 {
        self.next() % n
    }
    fn chance(&mut self, percent: u32) -> bool {
        self.below(100) < percent
    }
    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len() as u32) as usize]
    }
    fn f(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * (self.next() as f32 / u32::MAX as f32)
    }
    fn v3(&mut self, r: f32) -> Vec3 {
        Vec3::new(self.f(-r, r), self.f(-r, r), self.f(-r, r))
    }
}

const FAULTS: [CameraFault; 27] = [
    CameraFault::IgnoreDeadZone,
    CameraFault::BoundsOnCenter,
    CameraFault::BoundsUnrotated,
    CameraFault::IgnoreClearance,
    CameraFault::ClearanceWrongSegment,
    CameraFault::FrameWholeView,
    CameraFault::FrameBreaksLimit,
    CameraFault::FrameWalksTwice,
    CameraFault::FrameSkipsUnchanged,
    CameraFault::StatefulShake,
    CameraFault::ShakeEmptyStepsInner,
    CameraFault::ShakeEmptySkipsCut,
    CameraFault::BlendLongArc,
    CameraFault::BlendSkipsFrom,
    CameraFault::BlendInterruptDropsRunning,
    CameraFault::ZeroBlendSkipsReset,
    CameraFault::CutSkipsReset,
    CameraFault::CloneSharesMotion,
    CameraFault::CloneSharesClearance,
    CameraFault::DirectorSkipsInactive,
    CameraFault::DirectorStickyCut,
    CameraFault::DirectorNestsBlends,
    CameraFault::DirectorSwitchJumps,
    CameraFault::DropCut,
    CameraFault::DropMoving,
    CameraFault::SnapBelowResolution,
    CameraFault::StepPastAim,
];
const CURVES: [Curve; 5] = [Curve::Linear, Curve::EaseIn, Curve::EaseOut, Curve::EaseInOut, Curve::Step];

fn fault(g: &mut Rng) -> Option<CameraFault> {
    if g.chance(30) {
        let f = g.pick(&FAULTS);
        note(&format!(" {f:?}"));
        Some(f)
    } else {
        None
    }
}
fn lens(g: &mut Rng) -> Lens {
    let l = if g.chance(50) {
        Lens::orthographic(g.pick(&[1., 7., 20., 60.]))
    } else {
        Lens::perspective(g.pick(&[0.4, 1., 2.5]), g.pick(&[0.01, 0.1, 1.]))
    };
    if g.chance(20) {
        l.with_shift(Vec2::new(g.f(-0.5, 0.5), g.f(-0.5, 0.5)))
    } else {
        l
    }
}
fn duration(g: &mut Rng) -> u32 {
    g.pick(&[0, 1, 2, 3, 7, 20, u32::MAX])
}
fn follow(g: &mut Rng, hero: Entity) -> Follow {
    note(" follow(");
    let l = lens(g);
    let hero = target(g, hero);
    let mut f = Follow::new(hero, l);
    if g.chance(50) {
        f = f.offset(g.v3(12.));
    }
    if g.chance(30) {
        f = f.look_from(Vec3::new(g.f(-3., 3.), g.f(2., 8.), g.f(6., 14.)), Vec3::Y);
    } else if g.chance(20) {
        f = f.rotation(Quat::from_axis_angle(Vec3::Z, g.f(-1., 1.)));
    }
    if g.chance(50) {
        f = f.dead_zone(Vec2::new(g.pick(&[0., 0.1, 0.25, 1.]), g.pick(&[0., 0.2, 1.])));
    }
    if g.chance(60) {
        f = f.half_life(g.pick(&[0., 0.5, 4., 63.9, 64., 200.]));
    }
    if g.chance(40) {
        f = f.look_ahead(g.pick(&[0., 3., 6.]), g.pick(&[0., 2., 4.]));
    }
    if g.chance(35) {
        let lo = Vec2::new(g.f(-30., -2.), g.f(-20., -2.));
        let hi = Vec2::new(g.f(2., 30.), g.f(2., 20.));
        f = f.bounds(Bounds::new(lo, hi));
    }
    if let Some(x) = fault(g) {
        f = f.seeded(x);
    }
    note(")");
    f
}
// A clearance with state: shared between copies only under
// CloneSharesClearance, so sharing changes later answers.
struct Counting(std::cell::Cell<u32>);
impl Clearance for Counting {
    fn clear(&self, _: &Read, _: Vec3, _: Vec3) -> f32 {
        let n = self.0.get();
        self.0.set(n + 1);
        [1., 0.5, 0.8, 0.2][(n % 4) as usize]
    }
    fn clone_clearance(&self) -> Box<dyn Clearance> {
        Box::new(Counting(std::cell::Cell::new(self.0.get())))
    }
}
fn wall(w: &Read, _: Vec3, _: Vec3) -> f32 {
    w.resource::<Wall>().fraction
}
fn orbit(g: &mut Rng, hero: Entity) -> Orbit {
    note(" orbit(");
    let hero = target(g, hero);
    let mut o = Orbit::new::<Aim>(hero, lens(g), |a| (a.yaw, a.pitch));
    if g.chance(50) {
        o = o.pivot_offset(g.v3(2.));
    }
    if g.chance(60) {
        o = o.distance(g.pick(&[0.5, 4., 12., 40.]));
    }
    if g.chance(50) {
        o = o.aim_half_life(g.pick(&[0., 1., 5., 64.]));
    }
    if g.chance(40) {
        let lo = g.f(-1.5, 0.);
        o = o.pitch_limits(lo, g.f(lo, 1.5));
    }
    // A fault may be seeded before or after the clearance is set.
    let early = g.chance(30);
    if early {
        if let Some(x) = fault(g) {
            o = o.seeded(x);
        }
    }
    if g.chance(40) {
        o = o.clearance(wall);
    } else if g.chance(20) {
        o = o.clearance(|_: &Read, _: Vec3, _: Vec3| 0.25);
    } else if g.chance(30) {
        o = o.clearance(Counting(std::cell::Cell::new(0)));
    } else if g.chance(30) {
        // Depends on the swept segment, so two sweeps can disagree.
        o = o.clearance(|_: &Read, from: Vec3, to: Vec3| {
            let d = to - from;
            (6. / d.dot(d).sqrt()).min(1.)
        });
    }
    if g.chance(40) {
        let s = g.pick(&[0., 1., 3.]);
        o = o.distance_half_lives(s, s + g.pick(&[0., 2., 10.]));
    }
    if !early {
        if let Some(x) = fault(g) {
            o = o.seeded(x);
        }
    }
    note(")");
    o
}
fn frame(g: &mut Rng) -> Frame {
    note(" frame(");
    let mut f = Frame::new::<Focus>(lens(g));
    if g.chance(30) {
        f = f.rotation(look_rotation(Vec3::new(g.f(-0.5, 0.5), g.f(-0.8, -0.1), -1.), Vec3::Y));
    }
    if g.chance(50) {
        f = f.margin(g.pick(&[0., 0.08, 0.2, 0.49]));
    }
    if g.chance(50) {
        let lo = g.pick(&[0.5, 4., 30.]);
        f = f.limits(lo, lo * g.pick(&[1., 2., 50.]));
    }
    if g.chance(50) {
        f = f.half_life(g.pick(&[0., 3., 9.]));
    }
    if let Some(x) = fault(g) {
        f = f.seeded(x);
    }
    note(")");
    f
}
// A caller's own rig: a fixed shot, whose lens may be one no camera
// constructor accepts (Camera::lens is public).
#[derive(Clone, Copy)]
struct Fixed(Shot);
impl Rig for Fixed {
    fn step(&mut self, _: &Read, _: &RigTick) -> Shot {
        self.0
    }
    fn reframe(&self, _: &Read, _: &RigTick) -> Option<Camera> {
        Some(self.0.camera)
    }
    fn cut(&mut self) {}
    fn clone_rig(&self) -> Box<dyn Rig> {
        Box::new(*self)
    }
}
fn fixed(g: &mut Rng) -> Fixed {
    note(" fixed");
    let pose = Pose {
        translation: g.v3(10.),
        rotation: Quat::from_axis_angle(Vec3::Y, g.f(-3., 3.)),
        ..Pose::IDENTITY
    };
    let mut camera = Camera::new(pose, Lens::orthographic(g.pick(&[1., 4., 20.])));
    if g.chance(30) {
        if let Lens::Orthographic { height, .. } = &mut camera.lens {
            *height = g.pick(&[-3., 0., f32::NAN]);
        }
    }
    Fixed(Shot::new(camera, g.chance(20), g.chance(50)))
}
fn leaf(g: &mut Rng, hero: Entity) -> Box<dyn Rig> {
    match g.below(4) {
        0 => Box::new(follow(g, hero)),
        1 => Box::new(orbit(g, hero)),
        2 if g.chance(50) => Box::new(fixed(g)),
        _ => Box::new(frame(g)),
    }
}
fn shake(g: &mut Rng, hero: Entity, inner: Box<dyn Rig>) -> Shake<Box<dyn Rig>> {
    note(" shake(");
    let hero = target(g, hero);
    let mut s = if g.chance(70) {
        Shake::new::<Trauma>(inner, hero, |t| t.0, u64::from(g.next()) << g.below(33))
    } else {
        Shake::max::<Trauma>(inner, |t| t.0, u64::from(g.next()))
    };
    if g.chance(50) {
        s = s.max_translation(Vec3::new(g.f(0., 1.), g.f(0., 1.), g.f(0., 0.5)));
    }
    if g.chance(50) {
        s = s.max_rotation(Vec3::new(g.f(0., 0.1), g.f(0., 0.1), g.f(0., 0.1)));
    }
    if g.chance(30) {
        s = s.frequency(g.pick(&[0.5, 2., 30., 65536.]));
    }
    if let Some(x) = fault(g) {
        s = s.seeded(x);
    }
    note(")");
    s
}
fn blend(g: &mut Rng, hero: Entity, depth: u32) -> Blend {
    note(" blend(");
    let mut b = if g.chance(40) {
        Blend::of(rig(g, hero, depth))
    } else {
        let (a, c) = (rig(g, hero, depth), rig(g, hero, depth));
        Blend::between(a, c, duration(g), g.pick(&CURVES))
    };
    if let Some(x) = fault(g) {
        b = b.seeded(x);
    }
    note(")");
    b
}
fn director(g: &mut Rng, hero: Entity, depth: u32) -> Director {
    note(" director(");
    let n = 1 + g.below(3);
    let rigs = (0..n).map(|_| rig(g, hero, depth)).collect();
    let mut d = Director::new(rigs, mode_of);
    if g.chance(70) {
        d = d.blend(duration(g), g.pick(&CURVES));
    }
    if g.chance(25) {
        d = d.cut_on_switch();
    }
    if let Some(x) = fault(g) {
        d = d.seeded(x);
    }
    note(")");
    d
}
fn rig(g: &mut Rng, hero: Entity, depth: u32) -> Box<dyn Rig> {
    if depth == 0 || g.chance(45) {
        return leaf(g, hero);
    }
    match g.below(3) {
        0 => {
            let inner = rig(g, hero, depth - 1);
            Box::new(shake(g, hero, inner))
        }
        1 => Box::new(blend(g, hero, depth - 1)),
        _ => Box::new(director(g, hero, depth - 1)),
    }
}

enum Top {
    Any(Box<dyn Rig>),
    Blend(Blend),
    Director(Director),
    Frame(Frame),
    Shake(Shake<Box<dyn Rig>>),
    Follow(Follow),
    Orbit(Orbit),
}
impl Top {
    fn rig(&mut self) -> &mut dyn Rig {
        match self {
            Top::Any(r) => r,
            Top::Blend(r) => r,
            Top::Director(r) => r,
            Top::Frame(r) => r,
            Top::Shake(r) => r,
            Top::Follow(r) => r,
            Top::Orbit(r) => r,
        }
    }
    fn copy(&self) -> Top {
        match self {
            Top::Any(r) => Top::Any(r.clone_rig()),
            Top::Blend(r) => Top::Blend(r.clone()),
            Top::Director(r) => Top::Director(r.clone()),
            Top::Frame(r) => Top::Frame(r.clone()),
            Top::Shake(r) => Top::Shake(r.clone()),
            Top::Follow(r) => Top::Follow(r.clone()),
            Top::Orbit(r) => Top::Orbit(r.clone()),
        }
    }
}

fn bits(out: &mut String, x: f32) {
    let b = if x.is_nan() { f32::NAN.to_bits() } else { x.to_bits() };
    write!(out, " {b:x}").unwrap();
}
fn camera(out: &mut String, c: &Camera) {
    let p = c.pose;
    for x in [p.translation.x, p.translation.y, p.translation.z] {
        bits(out, x)
    }
    for x in [p.rotation.x, p.rotation.y, p.rotation.z, p.rotation.w] {
        bits(out, x)
    }
    for x in [p.scale.x, p.scale.y, p.scale.z] {
        bits(out, x)
    }
    match c.lens {
        Lens::Orthographic { height, shift, .. } => {
            out.push_str(" o");
            for x in [height, shift.x, shift.y] {
                bits(out, x)
            }
        }
        Lens::Perspective { fov_y, near, shift, .. } => {
            out.push_str(" p");
            for x in [fov_y, near, shift.x, shift.y] {
                bits(out, x)
            }
        }
        _ => out.push_str(" ?"),
    }
}
fn shot(out: &mut String, s: &Shot) {
    camera(out, &s.camera);
    write!(out, " {} {}", s.cut as u8, s.moving as u8).unwrap();
}
fn tick(g: &mut Rng, t: u64) -> RigTick {
    let size = g.pick(&[
        Size { width: 800., height: 600. },
        Size { width: 1024., height: 576. },
        Size { width: 320., height: 480. },
        Size { width: 1., height: 1. },
        Size { width: 0., height: 600. },
    ]);
    let insets = g.pick(&[
        Insets { top: 0., right: 0., bottom: 0., left: 0. },
        Insets { top: 40., right: 24., bottom: 64., left: 96. },
        Insets { top: 300., right: 0., bottom: 300., left: 0. },
        Insets { top: 10., right: 600., bottom: 0., left: 500. },
    ]);
    let mut settings = Settings::default();
    settings.reduced_motion = g.chance(15);
    let mut safe = safe_rect(size, insets);
    // An infinite view shift: every lens built for this view is refused.
    if g.chance(4) {
        safe.x = f32::MAX;
        safe.width = f32::MAX;
    }
    RigTick::new(Tick(t), size, safe, settings)
}

fn scenario(seed: u64, out: &mut String) {
    let mut g = Rng(seed);
    // The unscripted stage has one focus point, which the scenario moves.
    let scripted = g.chance(75);
    let mut sim = Sim::new::<Stage>(StageArgs { scripted }, 7, Identity::default()).unwrap();
    let hero = hero_of(&sim.world());
    let pose = Pose {
        translation: g.v3(10.),
        ..Pose::IDENTITY
    };
    let buddy = sim.edit(|w| w.spawn((Focus, Transform(pose), Aim::default(), Trauma(0.5))));
    BUDDY.with(|b| b.set(Some(buddy)));
    let (mut hero_alive, mut buddy_alive) = (true, true);
    let made = catch_unwind(AssertUnwindSafe(|| match g.below(8) {
        6 => Top::Follow(follow(&mut g, hero)),
        7 => Top::Orbit(orbit(&mut g, hero)),
        0 => Top::Blend(blend(&mut g, hero, 2)),
        1 => Top::Director(director(&mut g, hero, 2)),
        2 => Top::Frame(frame(&mut g)),
        3 => {
            let inner = rig(&mut g, hero, 1);
            Top::Shake(shake(&mut g, hero, inner))
        }
        _ => Top::Any(rig(&mut g, hero, 2)),
    }));
    if std::env::var("CAM_SHOW").is_ok() {
        DESC.with(|d| eprintln!("{}", d.borrow()));
    }
    DESC.with(|d| d.borrow_mut().clear());
    let mut top = match made {
        Ok(top) => top,
        Err(e) => return panic_line(out, "new", e),
    };
    let mut copy: Option<Top> = None;
    let mut t = 0u64;
    let mut previous: Option<Shot> = None;
    for _ in 0..40 {
        let action = g.below(20);
        if action < 9 {
            sim.step(1);
            t += 1;
        }
        if hero_alive && !scripted && g.chance(60) {
            let r = g.pick(&[1., 10., 100.]);
            let at = g.v3(r);
            sim.edit(|w| w.require_mut::<Transform>(hero).0.translation = at);
        }
        let mode = g.below(4) as u8;
        if hero_alive && g.chance(30) {
            sim.edit(|w| w.require_mut::<Mode>(hero).0 = mode);
        }
        if hero_alive && g.chance(10) {
            let trauma = g.pick(&[0., 0.3, 1., 2., f32::INFINITY, -1.]);
            sim.edit(|w| w.require_mut::<Trauma>(hero).0 = trauma);
        }
        if hero_alive && !scripted && g.chance(30) {
            let aim = Aim {
                yaw: g.f(-4., 4.),
                pitch: g.f(-1.5, 1.5),
            };
            sim.edit(|w| *w.require_mut::<Aim>(hero) = aim);
        }
        if g.chance(15) {
            let fraction = g.pick(&[1., 0.4, 0., 0.25, 0.9]);
            sim.edit(|w| w.resource_mut::<Wall>().fraction = fraction);
        }
        if buddy_alive && g.chance(5) {
            sim.edit(|w| w.despawn(buddy));
            buddy_alive = false;
            writeln!(out, "despawn buddy").unwrap();
        }
        if hero_alive && !scripted && g.chance(2) {
            sim.edit(|w| w.despawn(hero));
            hero_alive = false;
            writeln!(out, "despawn hero").unwrap();
        }
        if action == 15 {
            copy = Some(top.copy());
            writeln!(out, "{action} copy").unwrap();
            continue;
        }
        let at = tick(&mut g, t);
        let w = sim.world();
        let n = g.below(40);
        let on_copy = copy.is_some() && g.chance(30);
        let label = if on_copy { format!("c{action}") } else { action.to_string() };
        let target = if on_copy { copy.as_mut().unwrap() } else { &mut top };
        let result = catch_unwind(AssertUnwindSafe(|| {
            let mut line = String::new();
            match action {
                0..=11 => {
                    let s = target.rig().step(&w, &at);
                    shot(&mut line, &s);
                    previous = Some(s);
                }
                12 => match target.rig().reframe(&w, &at) {
                    Some(c) => camera(&mut line, &c),
                    None => line.push_str(" none"),
                },
                13 => {
                    // Callers may pass any shot as the previous one.
                    let mut p = previous;
                    if p.is_none() || g.chance(50) {
                        let pose = Pose {
                            translation: g.v3(20.),
                            ..Pose::IDENTITY
                        };
                        p = Some(Shot::new(Camera::new(pose, lens(&mut g)), g.chance(50), g.chance(50)));
                    }
                    shot(&mut line, &target.rig().reframe_shot(&w, &at, p.unwrap()));
                }
                14 => target.rig().cut(),
                _ => match target {
                    Top::Blend(b) => match n % 4 {
                        0 => b.cut_to(leaf(&mut g, hero)),
                        1 => b.elapse_to(n),
                        _ => {
                            let d = duration(&mut g);
                            b.blend_to(leaf(&mut g, hero), d, g.pick(&CURVES));
                        }
                    },
                    Top::Director(d) => {
                        if n % 2 == 0 {
                            d.elapse_to(n);
                        } else if let Some(r) = d.rig_mut(n as usize % 4) {
                            r.cut();
                        }
                        write!(line, " {:?} {} {}", d.live(), d.is_blending() as u8, d.blend_nodes()).unwrap();
                    }
                    Top::Frame(f) => {
                        write!(line, " {} {}", f.outside_count(), f.targets_read()).unwrap();
                        let x = f.clone();
                        match n % 5 {
                            0 => f.reset_work(),
                            1 => *f = x.margin(g.pick(&[0., 0.1, 0.3])),
                            2 => *f = x.limits(g.pick(&[0.5, 5.]), g.pick(&[5., 60.])),
                            3 => *f = x.half_life(g.pick(&[0., 3.])),
                            _ => {}
                        }
                    }
                    Top::Shake(s) => s.inner_mut().cut(),
                    // Builders also apply to a rig that has already stepped.
                    Top::Follow(f) => {
                        let x = f.clone();
                        *f = match n % 5 {
                            0 => x.offset(g.v3(8.)),
                            1 => x.half_life(g.pick(&[0., 2., 70.])),
                            2 => x.look_ahead(g.pick(&[0., 4.]), g.pick(&[0., 3., f32::MAX])),
                            3 => x.dead_zone(Vec2::new(g.pick(&[0., 0.3]), g.pick(&[0., 0.5]))),
                            _ => x.rotation(Quat::from_axis_angle(Vec3::Z, g.f(-1., 1.))),
                        };
                    }
                    Top::Orbit(o) => {
                        let x = o.clone();
                        *o = match n % 5 {
                            0 => x.distance(g.pick(&[0.5, 3., 20.])),
                            1 => x.aim_half_life(g.pick(&[0., 2., 200.])),
                            2 => x.pitch_limits(g.f(-1.5, -0.5), g.f(0.2, 1.5)),
                            3 => x.distance_half_lives(g.pick(&[0., 2.]), g.pick(&[2., 9.])),
                            _ => x.pivot_offset(g.v3(2.)),
                        };
                    }
                    Top::Any(_) => {}
                },
            }
            if let Top::Blend(b) = target {
                write!(line, " b{}", b.is_blending() as u8).unwrap();
            }
            line
        }));
        match result {
            Ok(line) => writeln!(out, "{label}{line}").unwrap(),
            // The rig keeps what it wrote before the panic, as Rust's does,
            // and the scenario continues with it.
            Err(e) => panic_line(out, &label, e),
        }
    }
}
fn panic_line(out: &mut String, label: &str, e: Box<dyn std::any::Any + Send>) {
    let msg = e
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| e.downcast_ref::<&str>().copied())
        .unwrap_or("non-text panic");
    writeln!(out, "{label} panic {msg}").unwrap();
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let count: u64 = std::env::var("CAM_FUZZ").ok().and_then(|s| s.parse().ok()).unwrap_or(600);
    let mut out = String::new();
    let only: Option<u64> = std::env::var("CAM_ONLY").ok().and_then(|s| s.parse().ok());
    for seed in 0..count {
        if only.is_some_and(|o| o != seed) {
            continue;
        }
        writeln!(out, "scenario {seed}").unwrap();
        scenario(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x5eed, &mut out);
    }
    print!("{out}");
}
