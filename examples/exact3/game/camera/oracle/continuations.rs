// Refusals that Rust raises after writing part of a rig's state, and the
// call that follows each on the same rig (the second audit, F1-F3). A
// panic keeps every field written before it, so K commits its state too.
use super::edges::rejected;
use super::fixtures::*;
use super::*;

fn ortho_at(x: f32, height: f32) -> Shot {
    let pose = Pose {
        translation: Vec3::new(x, 0., 0.),
        ..Pose::IDENTITY
    };
    Shot::new(Camera::new(pose, Lens::orthographic(1.)), false, false).with_height(height)
}
trait Height {
    fn with_height(self, h: f32) -> Self;
}
impl Height for Shot {
    // Fill the public field directly: an invalid height is the point.
    fn with_height(mut self, h: f32) -> Self {
        if let Lens::Orthographic { height, .. } = &mut self.camera.lens {
            *height = h
        }
        self
    }
}

pub fn refusals() {
    let mut sim = Sim::new::<Stage>(StageArgs { scripted: false }, 7, Identity::default()).unwrap();
    let hero = hero_of(&sim.world());
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let b = f32::to_bits;
    let at = view(0);
    let a = args(at);
    // H: an infinite view shift, so every lens built for it is refused.
    let mut far = at;
    far.safe.x = f32::MAX;
    far.safe.width = f32::MAX;
    let h = args(far);
    let shift = [153, 153, b(f32::INFINITY)];
    let (left, right) = (ortho_at(-4., 2.), ortho_at(12., 2.));
    let p = {
        let w = sim.world();
        w.admit_world_pose(hero, &w.get::<WorldPose>(hero).unwrap()).translation
    };

    // F1. An interrupted Director projects its frozen source first: the
    // shift is refused before the destination is asked for anything.
    println!();
    let mut d = Director::new(vec![Box::new(FixedRig(left)), Box::new(FixedRig(right))], mode_of)
        .blend(5, Curve::Linear);
    set(5, &[6, 2]);
    set(30, &[5, 0]);
    for (n, choice) in [0u8, 1, 0].into_iter().enumerate() {
        sim.edit(|w| w.require_mut::<Mode>(hero).0 = choice);
        let tick = view(n as u64);
        let a = args(tick);
        row(1, &a, 15, 0, &[]);
        row(1, &[&a[..], &[u32::from(choice)]].concat(), 16, 3, &[0]);
        row(1, &[&a[..], &shot(left)].concat(), 16, 3, &[1]);
        answer(1, &[&a[..], &shot(right)].concat(), d.step(&sim.world(), &tick));
    }
    rejected(2, &h, 153, &shift, "shift.x=inf", || d.reframe(&sim.world(), &far));

    // F2. A refused interpolation has already advanced the transition:
    // the next step ends it and shows the destination.
    println!();
    let bad = ortho_at(0., -3.);
    let mut r = Blend::between(FixedRig(bad), FixedRig(right), 2, Curve::Linear);
    set(5, &[5, 2, 0, 1]);
    row(1, &a, 16, 3, &[0]);
    row(1, &[&a[..], &shot(right)].concat(), 16, 3, &[1]);
    rejected(1, &[&a[..], &shot(bad)].concat(), 150, &[150, 150, b(-3.)], "height=-3", || {
        r.step(&sim.world(), &at)
    });
    row(1, &a, 16, 3, &[0]);
    row(1, &[&a[..], &shot(right)].concat(), 16, 3, &[1]);
    row(1, &[&a[..], &shot(bad)].concat(), 19, 183, &shot(r.step(&sim.world(), &at)));

    // A refused Director switch keeps the new live rig and the transition.
    println!();
    let dest = ortho_at(5., -8.);
    let mut d = Director::new(vec![Box::new(FixedRig(left)), Box::new(FixedRig(dest))], mode_of)
        .blend(2, Curve::Linear);
    set(5, &[6, 2]);
    set(30, &[2, 0]);
    for (n, choice) in [0u8, 1, 1].into_iter().enumerate() {
        sim.edit(|w| w.require_mut::<Mode>(hero).0 = choice);
        let tick = view(n as u64);
        let a = args(tick);
        row(1, &a, 15, 0, &[]);
        row(1, &[&a[..], &[u32::from(choice)]].concat(), 16, 3, &[0]);
        row(1, &[&a[..], &shot(left)].concat(), 16, 3, &[1]);
        let last = [&a[..], &shot(dest)].concat();
        if n == 1 {
            rejected(1, &last, 150, &[150, 150, b(-8.)], "height=-8", || {
                d.step(&sim.world(), &tick)
            });
        } else {
            answer(1, &last, d.step(&sim.world(), &tick));
        }
    }
    sim.edit(|w| w.require_mut::<Mode>(hero).0 = 0);

    // A refused Follow step has already taken its pending cut.
    println!();
    let lens = Lens::orthographic(1.);
    let bounds = Bounds::new(Vec2::new(-1., -1.), Vec2::new(1., 1.));
    let mut f = Follow::new(hero, lens).bounds(bounds);
    new(1, lens);
    set(16, &[b(-1.), b(-1.), b(1.), b(1.)]);
    f.cut();
    row(4, &[], 0, 0, &[]);
    row(1, &h, 10, 0, &[]);
    rejected(1, &[&h[..], &v(p)].concat(), 153, &shift, "shift.x=inf", || f.step(&sim.world(), &far));
    row(1, &a, 10, 0, &[]);
    answer(1, &[&a[..], &v(p)].concat(), f.step(&sim.world(), &at));

    // A refused Frame projection has already read its targets. The saved
    // state holds the read count at words 53 and 54.
    println!();
    let f = Frame::new::<Transform>(lens);
    new(3, lens);
    row(2, &h, 13, 0, &[]);
    let mut q = h.clone();
    q.resize(50, 0);
    q.extend(v(p));
    rejected(2, &q, 153, &shift, "shift.x=inf", || f.reframe(&sim.world(), &far));
    let reads = f.targets_read();
    row(8, &[0], 0, 53, &[reads as u32, (reads >> 32) as u32]);

    // A refused shaken step has already taken its pending cut.
    println!();
    sim.edit(|w| w.require_mut::<Trauma>(hero).0 = 1.);
    let shaky = ortho_at(0., -7.);
    let mut s = Shake::new::<Trauma>(FixedRig(shaky), hero, |t| t.0, 12);
    set(5, &[4, 12]);
    s.cut();
    row(4, &[], 18, 3, &[0]);
    row(4, &[], 0, 0, &[]);
    row(1, &a, 16, 3, &[0]);
    row(1, &[&a[..], &shot(shaky)].concat(), 14, 0, &[]);
    rejected(1, &[&a[..], &[b(1.)]].concat(), 150, &[150, 150, b(-7.)], "height=-7", || {
        s.step(&sim.world(), &at)
    });
    *s.inner_mut() = FixedRig(right);
    row(1, &a, 16, 3, &[0]);
    row(1, &[&a[..], &shot(right)].concat(), 14, 0, &[]);
    answer(1, &[&a[..], &[b(1.)]].concat(), s.step(&sim.world(), &at));
    sim.edit(|w| w.require_mut::<Trauma>(hero).0 = 0.);

    // F3. A fresh Orbit projection builds its lens before it looks up the
    // pivot or reads the aim: an absent target and an unreadable aim both
    // still give the shift refusal.
    for read in [(|_: &Aim| (0., 0.)) as fn(&Aim) -> (f32, f32), |_| (f32::NAN, 0.)] {
        println!();
        let o = Orbit::new::<Aim>(hero, lens, read);
        new(2, lens);
        rejected(2, &h, 153, &shift, "shift.x=inf", || o.reframe(&sim.world(), &far));
    }
    let ghost = sim.edit(|w| w.spawn((Focus,)));
    sim.edit(|w| {
        w.despawn(ghost);
    });
    println!();
    let o = Orbit::new::<Aim>(ghost, lens, |a| (a.yaw, a.pitch));
    new(2, lens);
    rejected(2, &h, 153, &shift, "shift.x=inf", || o.reframe(&sim.world(), &far));
    // The step that completes a transition publishes through the hook:
    // DropMoving clears the destination's motion.
    println!();
    let mut busy = right;
    busy.moving = true;
    let mut r = Blend::between(FixedRig(left), FixedRig(busy), 1, Curve::Linear)
        .seeded(CameraFault::DropMoving);
    set(5, &[5, 1, 0, 1]);
    set(8, &[25]);
    row(1, &a, 16, 3, &[0]);
    row(1, &[&a[..], &shot(busy)].concat(), 16, 3, &[1]);
    row(1, &[&a[..], &shot(left)].concat(), 19, 183, &shot(r.step(&sim.world(), &at)));
    // Non-uniform scales survive the state words between a transition's
    // requests and are interpolated per axis.
    println!();
    let scaled = |x: f32, scale: Vec3| {
        let mut s = ortho_at(x, 2.);
        s.camera.pose.scale = scale;
        s
    };
    let (from, to) = (scaled(0., Vec3::new(1., 2., 3.)), scaled(6., Vec3::new(3., 5., 7.)));
    let mut r = Blend::between(FixedRig(from), FixedRig(to), 3, Curve::Linear);
    set(5, &[5, 3, 0, 1]);
    row(1, &a, 16, 3, &[0]);
    row(1, &[&a[..], &shot(to)].concat(), 16, 3, &[1]);
    answer(1, &[&a[..], &shot(from)].concat(), r.step(&sim.world(), &at));
    std::panic::set_hook(old);
}
