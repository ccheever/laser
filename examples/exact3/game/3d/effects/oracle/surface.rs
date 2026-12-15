use exact_game_3d::{Atmosphere, GrowTrack, SurfaceEffect, SurfacePattern};
use exact_game_core::{
    data::{find, fnv1a, Replaced},
    Entity, Owner, Tick, ViewId,
};
include!("surface_reference.rs");
struct Probe {
    grow: Option<Tick>,
    animated: bool,
}
impl Probe {
    fn grow_end(&self) -> Option<Tick> {
        self.grow
    }
    fn animated_surface(&self) -> bool {
        self.animated
    }
}

fn write(name: &str, words: &[u32]) {
    std::fs::write(
        name,
        words
            .iter()
            .flat_map(|n| n.to_le_bytes())
            .collect::<Vec<_>>(),
    )
    .unwrap()
}
fn pair(n: u64) -> [u32; 2] {
    [n as u32, (n >> 32) as u32]
}
fn atmo(i: u32) -> Atmosphere {
    let mut a = Atmosphere::default();
    if i == 0 {
        return a;
    }
    let f = |n: u32| f32::from_bits((i * 3073 + n * 7711) ^ 0xc06571b3);
    a.wind = [f(1), f(2), if i % 4 == 1 { 0.7 } else { 0.0 }, f(4)];
    a.dusk_colour = [f(5), f(6), f(7)];
    a.dusk_strength = f(8);
    a.linear_fog = [f(9), f(10), f(11)];
    a.tick_hz = [f32::NAN, 0.0, 1.0, 0.99, 60.0, f32::INFINITY, -1.0, 1.1][(i % 8) as usize];
    a.rim_colour = [f(12), f(13), f(14)];
    a.rim_strength = f(15);
    a.clouds = [
        if i % 4 >= 2 { 1.0 } else { 0.0 },
        f(16),
        if i % 4 == 3 { 2.0 } else { 0.0 },
        f(17),
    ];
    a
}
fn main() {
    let mut values = vec![];
    let list = exact_game_3d::effects_list();
    values.extend(pair(list.id.0));
    values.extend(pair(list.looks[0].id));
    values.extend([
        SurfaceEffect::default() as u32,
        SurfacePattern::default() as u32,
    ]);
    for i in 0..16 {
        let a = atmo(i);
        let mut words = encode(&a)
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
            .collect::<Vec<_>>();
        let hz = words[11];
        words[11] = a.tick_hz.to_bits();
        values.extend(&words[..20]);
        values.push(hz);
    }
    for start in [0, 1 << 32, u64::MAX - 8, u64::MAX] {
        for ticks in [0, 1, 8, 9, u32::MAX] {
            let g = GrowTrack::new(start, ticks, -0.0, 2.5);
            values.extend(pair(g.start_tick));
            values.extend([
                g.duration_ticks,
                g.from_scale.to_bits(),
                g.to_scale.to_bits(),
            ]);
            values.extend(pair(g.end_tick().0));
        }
    }
    write("air.bin", &values);
    let mut state = Effects::default();
    let mut edits = vec![];
    let mut seed = 1302253u32;
    let mut random = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    for i in 0..192 {
        let kind = random() % 5;
        let index = random() % 4;
        let o = Owner::Entity(Entity {
            index,
            generation: 1,
        });
        let scope = if i < 30 { 0 } else { random() % 3 };
        let view = (scope != 0).then_some(ViewId(scope));
        let part = random() % 3;
        let end = if i % 5 == 2 {
            0
        } else {
            (u64::from(random()) << 32) | u64::from(random())
        };
        let grow = random() % 2 == 0;
        let animated = i % 4 == 0;
        let n = random() % 16;
        let a = atmo(n);
        let mut changed = false;
        match kind {
            0 | 1 => {
                if view.is_none() {
                    changed = state.atmosphere(&o, (kind == 1).then_some(&a));
                }
            }
            2 => state.note_record(view, &o, part, animated),
            3 => state.model(
                view,
                &o,
                Some(&Probe {
                    grow: grow.then_some(Tick(end)),
                    animated,
                }),
            ),
            _ => state.forget_view(ViewId(scope)),
        }
        edits.extend([kind, index, scope, part, n, grow as u32, animated as u32]);
        edits.extend(pair(end));
        edits.push(changed as u32);
        if changed {
            let cur = state.held.as_ref().map(|(_, a)| *a).unwrap_or_default();
            edits.extend(pair(fnv1a(&encode(&cur))));
        } else {
            edits.extend([0, 0]);
        }
        for view in 0..3 {
            let deadline = state.until(ViewId(view));
            edits.push(deadline.is_some() as u32);
            edits.extend(pair(deadline.map_or(0, |t| t.0)));
        }
        edits.push((state.deadlines.len() + state.animated_records.len()) as u32);
    }
    write("dead.bin", &edits);
    let mut texts = vec![];
    for i in 0..16 {
        let mut fx = Effects::default();
        fx.index = [0, 12, 9999, u32::MAX][i % 4];
        fx.timber = i & 1 != 0;
        fx.translucency = i & 2 != 0;
        fx.no_dither_discard = i & 4 != 0;
        let models = i & 8 != 0;
        let mut text = include_str!("anchors.txt").to_owned();
        fx.text(models, &mut text);
        texts.push(fx.index);
        texts.push(text.len() as u32);
        texts.extend(pair(fnv1a(text.as_bytes())));
    }
    write("splices.bin", &texts);
}
