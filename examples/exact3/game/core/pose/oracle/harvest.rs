// Included inside hier::affine in the scratch oracle. Observe completed calls.
pub(crate) mod capture {
    use super::*;
    use std::{
        cell::RefCell,
        fs::File,
        io::{BufWriter, Write},
    };

    struct Trace {
        file: BufWriter<File>,
        counts: [u64; 12],
        long: Option<BufWriter<File>>,
    }

    impl Trace {
        fn open() -> Self {
            let t = std::thread::current();
            let name = t.name().unwrap_or("worker");
            let path = std::path::Path::new(env!("POSE_TRACE")).join(name.replace(':', "_"));
            let mut file = BufWriter::new(File::create_new(&path).unwrap());
            writeln!(file, "{name}").unwrap();
            Self {
                file,
                counts: [0; 12],
                long: name.contains("old_step").then(|| {
                    let target = path
                        .parent()
                        .unwrap()
                        .with_file_name("complete")
                        .join(path.file_name().unwrap());
                    BufWriter::with_capacity(1 << 20, File::create_new(target).unwrap())
                }),
            }
        }
    }

    thread_local! { static TRACE: RefCell<Trace> = RefCell::new(Trace::open()); }

    pub fn pose(p: Pose) -> [f32; 10] {
        let (t, q, s) = (p.translation, p.rotation, p.scale);
        [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z]
    }

    pub(super) fn frame(f: Frame) -> [f32; 26] {
        let mut a = [0.; 26];
        a[..10].copy_from_slice(&pose(f.pose));
        if let Some(m) = f.matrix {
            a[10..].copy_from_slice(&m.columns().as_flattened()[..]);
        }
        a
    }

    pub fn emit(op: u32, flags: u32, faults: u32, inputs: &[&[f32]], result: u32, output: &[f32]) {
        TRACE.with_borrow_mut(|t| {
            let i = &mut t.counts[usize::try_from(op).unwrap()];
            *i += 1;
            let mut packet = [0u32; 66];
            packet[..4].copy_from_slice(&[op, flags, faults, result]);
            for (dst, v) in packet[4..40]
                .iter_mut()
                .zip(inputs.iter().flat_map(|x| x.iter()))
            {
                *dst = v.to_bits();
            }
            for (dst, v) in packet[40..].iter_mut().zip(output) {
                *dst = if v.is_nan() {
                    f32::NAN.to_bits()
                } else {
                    v.to_bits()
                };
            }
            let bytes = packet.map(u32::to_le_bytes);
            if let Some(full) = &mut t.long {
                full.write_all(bytes.as_flattened()).unwrap();
                // Keep a deterministic spread through both 5,000-edit worlds for Pilot.
                if *i > 32 && *i % 4093 != 0 {
                    return;
                }
            }
            t.file.write_all(bytes.as_flattened()).unwrap();
        });
    }

    pub(super) fn child(
        f: Frame,
        local: Option<Pose>,
        h: &Hier,
        root: bool,
        result: Frame,
        before: u64,
    ) {
        let flags = f.matrix.is_some() as u32 + 2 * local.is_some() as u32 + 4 * root as u32;
        let count = u32::try_from(h.work().compositions - before).unwrap();
        emit(
            0,
            flags,
            h.faults.get() as u32,
            &[&frame(f), &pose(local.unwrap_or_default())],
            result.matrix.is_some() as u32 + 2 * count,
            &frame(result),
        );
    }

    pub(super) fn stored(w: &World, e: Option<Entity>, result: Frame) {
        let parented = e.is_some_and(|e| links(w, e).parent.is_some());
        let local = e.and_then(|e| local(w, e));
        let input = if parented {
            Frame {
                pose: w.store.require::<WorldPose>(e.unwrap()).0,
                matrix: w
                    .store
                    .get::<WorldMatrix>(e.unwrap())
                    .map(|m| Affine::read(m.0)),
            }
        } else {
            Frame {
                pose: local.unwrap_or_default(),
                matrix: None,
            }
        };
        let flags = input.matrix.is_some() as u32
            + 2 * local.is_some() as u32
            + 4 * parented as u32
            + 8 * e.is_some() as u32;
        emit(
            1,
            flags,
            w.hier.faults.get() as u32,
            &[&frame(input)],
            result.matrix.is_some() as u32,
            &frame(result),
        );
    }

    #[test]
    fn pose_edge_vectors() {
        let h = Hier::default();
        let mut seed = 0x5eed_3081u32;
        let mut value = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed as i32 as f32) * 2.0f32.powi(-30)
        };
        let edges = [
            0.,
            -0.,
            f32::from_bits(1),
            f32::MIN_POSITIVE,
            1e-39,
            1e-20,
            1e20,
            f32::MAX,
            1e-5,
            1e-6,
            f32::INFINITY,
            f32::NEG_INFINITY,
            f32::NAN,
            -1.,
        ];
        let mut matrices = vec![];
        for i in 0..192 {
            let mut cols = std::array::from_fn(|_| Vec3::new(value(), value(), value()));
            if i < edges.len() * 4 {
                cols[i % 4].x = edges[i / 4];
            }
            matrices.push(Affine(cols));
        }
        for k in edges {
            matrices.push(Affine([Vec3::X * k, Vec3::Y * k, Vec3::Z * k, Vec3::ONE]));
            for j in [1e-5f32, 1e-6] {
                for b in [j.to_bits() - 1, j.to_bits(), j.to_bits() + 1] {
                    let x = f32::from_bits(b);
                    matrices.push(Affine([Vec3::X, Vec3::new(x, k, 0.), Vec3::Z, Vec3::ZERO]));
                    matrices.push(Affine([Vec3::X, Vec3::new(k, x, 0.), Vec3::Z, Vec3::ZERO]));
                }
            }
        }
        for m in matrices {
            let a = m.inverse(&h);
            let _ = (
                m.finite(),
                m.invertible(&h),
                a.finite(),
                m.mul(a),
                finite(m.nearest(&h)),
            );
            emit(
                9,
                0,
                0,
                &[m.columns().as_flattened()],
                m.shears(&h) as u32,
                &[],
            );
        }
        for i in 0..10 {
            let mut a = pose(Pose::IDENTITY);
            a[i] = f32::NEG_INFINITY;
            let p = posed(
                Vec3::new(a[0], a[1], a[2]),
                Quat {
                    x: a[3],
                    y: a[4],
                    z: a[5],
                    w: a[6],
                },
                Vec3::new(a[7], a[8], a[9]),
            );
            let _ = finite(p);
        }
        let other = Frame {
            pose: Pose {
                translation: Vec3::ONE,
                ..Pose::IDENTITY
            },
            matrix: None,
        };
        let _ = other.child(Some(Pose::IDENTITY), &h, true);
        for fault in [0, 1 << 27, 1 << 13] {
            h.faults.set(fault);
            for local in [
                None,
                Some(Pose {
                    rotation: Quat {
                        w: 2.,
                        ..Quat::default()
                    },
                    ..Pose::IDENTITY
                }),
            ] {
                let _ = ROOT.child(local, &h, true);
            }
        }
        // A NaN in the first column must not hide either remaining scale.
        let turn = Quat {
            x: 0.38268343,
            y: 0.,
            z: 0.,
            w: 0.9238795,
        };
        h.faults.set(0);
        for scale in [
            Vec3::new(1., 2., 3.),
            Vec3::new(2., 2., 3.),
            Vec3::new(2., 2., 2.),
        ] {
            let parent = Frame {
                pose: Pose {
                    scale,
                    ..Pose::IDENTITY
                },
                matrix: None,
            };
            for s in [Vec3::new(f32::NAN, 0., 0.), Vec3::ONE] {
                let _ = parent.child(Some(posed(Vec3::ZERO, turn, s)), &h, false);
            }
        }
        // The inverse power of two crosses 1e-10 between exponents 33 and 34.
        for mask in [0, 1 << 24] {
            h.faults.set(mask);
            for bits in [0x50000000, 0x507fffff, 0x50800000] {
                let k = f32::from_bits(bits);
                let m = Affine([Vec3::X * k, Vec3::Y * k, Vec3::Z * k, Vec3::new(5., 6., 7.)]);
                let _ = m.nearest(&h);
            }
            let m = Affine([
                Vec3::new(f32::NAN, 0., 0.),
                Vec3::Y * 1e30,
                Vec3::Z * 1e30,
                Vec3::new(1., 2., 3.),
            ]);
            let _ = m.nearest(&h);
        }
    }
}
