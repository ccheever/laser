use exact_game_core::{
    math::{Pose, Quat, Vec3},
    Game, Identity, Input, Registration, Sim, Transform, World, WorldPose,
};
use std::io::Write;
include!("cases.rs");

struct Empty;
impl Game for Empty {
    type Args = ();
    fn registration() -> Registration {
        Registration::new()
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn main() {
    let mut dst = std::io::stdout().lock();
    let mut data = cases();
    let mut seed = 0xf82e_1d47u32;
    for _ in 0..64 {
        let mut f = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed as i32 as f32) / 268435456.0
        };
        data.push((
            "seed".into(),
            Pose {
                translation: Vec3::new(f(), f(), f()),
                rotation: Quat {
                    x: f(),
                    y: f(),
                    z: f(),
                    w: f(),
                },
                scale: Vec3::new(f(), f(), f()),
            },
        ));
    }
    data_vectors(&data);
    for (_, p) in data {
        let mut sim = Sim::new::<Empty>((), 1, Identity::default()).unwrap();
        let root = sim.edit(|w| w.spawn(Transform(p)));
        for kind in 0..4u32 {
            if kind == 1 {
                sim.edit(|w| {
                    let child = w.spawn(Transform(p));
                    w.set_parent(child, Some(root)).unwrap();
                });
            }
            if kind == 2 {
                sim.edit(|w| {
                    let parent = w.spawn(Transform(Pose::IDENTITY));
                    w.set_parent(root, Some(parent)).unwrap();
                });
            }
            if kind == 3 {
                sim.inject_hier(exact_game_core::HierFault::CopyAsGiven);
            }
            sim.edit(|w| {
                let n = w.pose_admissions();
                let answer = w.admit_world_pose(root.index, &WorldPose(p));
                for word in [kind, u32::try_from(w.pose_admissions() - n).unwrap()]
                    .into_iter()
                    .chain(bits(p))
                    .chain(bits(answer))
                {
                    let canonical = if f32::from_bits(word).is_nan() {
                        f32::NAN.to_bits()
                    } else {
                        word
                    };
                    dst.write_all(&canonical.to_le_bytes()).unwrap();
                }
            });
        }
    }
}

fn data_vectors(values: &[(String, Pose)]) {
    use exact_game_core::data::{self, About, Data, Form, Reader, SavedField, Shape};
    let mut dst = std::fs::File::create("data.bin").unwrap();
    let mut write = |v: u32| dst.write_all(&v.to_le_bytes()).unwrap();
    for world in [false, true] {
        let shape = if world {
            WorldPose::shape()
        } else {
            Transform::shape()
        };
        let about = if world {
            WorldPose::about()
        } else {
            Transform::about()
        };
        let Shape::Record(r) = shape else {
            unreachable!()
        };
        let Shape::Record(child) = &r.fields[0].shape else {
            unreachable!()
        };
        let About::Record(_, a) = about else {
            unreachable!()
        };
        let inline = if world {
            WorldPose::INLINE
        } else {
            Transform::INLINE
        };
        for id in [r.id, child.id] {
            write(id as u32);
            write((id >> 32) as u32);
        }
        write(r.fields[0].tag);
        write(u32::try_from(r.fields.len()).unwrap());
        write((a.form == Form::Positional) as u32);
        write(inline as u32);
        write(r.fields[0].default.is_some() as u32);
        for word in bits(if world {
            WorldPose::default().0
        } else {
            Transform::default().0
        }) {
            write(word);
        }
    }
    for i in 0..=40 {
        let buf = [0; 40];
        let mut r = Reader::new(&buf[..i]);
        let result = Transform::decode(&mut r);
        assert_eq!(result.is_ok(), i == 40);
        write(u32::try_from(r.position()).unwrap());
        let mut r = Reader::new(&buf[..i]);
        assert_eq!(WorldPose::skip(&mut r).is_ok(), i == 40);
        write(u32::try_from(r.position()).unwrap());
    }
    for (i, (_, p)) in values.iter().enumerate() {
        let mut words = bits(*p);
        if i % 7 == 0 {
            words[i % 10] = 0xff801235;
        }
        let raw = words.map(u32::to_le_bytes);
        let Transform(value) = data::decode(raw.as_flattened()).unwrap();
        let encoded = data::encode(&WorldPose(value));
        for w in words.into_iter().chain(bits(value)) {
            write(w);
        }
        for b in encoded.chunks_exact(4) {
            write(u32::from_le_bytes(b.try_into().unwrap()));
        }
        write((Transform(*p) == Transform(*p)) as u32);
        write((WorldPose(*p) == WorldPose(Pose::IDENTITY)) as u32);
        for word in bits(*p) {
            write(word);
        }
    }
    // Same step and first crossing as fallback_contract's unnormalized turn.
    let step = Quat::from_axis_angle(Vec3::new(0.48, 0.6, 0.64), 0.01);
    let mut q = Quat::IDENTITY;
    let n = (1..=1_000_000u32)
        .find(|_| {
            q = step * q;
            q.unit() != q
        })
        .unwrap();
    for x in [step.x, step.y, step.z, step.w] {
        write(x.to_bits());
    }
    write(n);
    let list = exact_game_core::list();
    write(list.id.0 as u32);
    write((list.id.0 >> 32) as u32);
    for c in list.columns {
        use exact_game_core::{By, Class};
        write(c.id as u32);
        write((c.id >> 32) as u32);
        write(match (c.class, c.writer) {
            (Class::Saved, By::Game) => 1,
            (Class::Saved, By::Engine) => 2,
            (Class::Derived, By::Engine) => 3,
            _ => unreachable!(),
        });
    }
}
