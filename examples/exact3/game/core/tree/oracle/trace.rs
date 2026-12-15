fn pose_words(p: Pose) -> [u32; 10] {
    let (t, q, s) = (p.translation, p.rotation, p.scale);
    [t.x, t.y, t.z, q.x, q.y, q.z, q.w, s.x, s.y, s.z].map(|x| {
        if x.is_nan() {
            0x7fc00000
        } else {
            x.to_bits()
        }
    })
}

// Preserve the order of every row in the two traversals. A sequence of
// single-digit entity indices uses one byte per item with zero as a stop.
fn packed(it: impl Iterator<Item = Entity>) -> u64 {
    it.fold(0, |v, e| (v << 8) | (1 + e.index as u64))
}

fn trace(seed: u64) {
    use std::io::Write;
    let mut dst = std::fs::File::create(format!("trace{seed}.bin")).unwrap();
    let mut roll = Roll(seed);
    let mut sim = empty(None).unwrap();
    let mut poses: Vec<_> = (0..8).map(|_| a_pose(&mut roll)).collect();
    poses[0].scale = Vec3::new(1.0, 2.0, 0.5);
    poses[1].rotation = turn(Vec3::Z, 40.0);
    poses[6].scale = Vec3::new(0.0, 1.0, 1.0);
    let all: Vec<_> = sim.edit(|w| {
        poses
            .iter()
            .enumerate()
            .map(|(i, &p)| {
                for v in pose_words(p) {
                    dst.write_all(&v.to_le_bytes()).unwrap();
                }
                w.spawn((Transform(p), Node(i as u32)))
            })
            .collect()
    });
    let mut push = |v: u64| dst.write_all(&v.to_le_bytes()).unwrap();
    let mut ops = vec![
        (1, 0, false),
        (2, 0, false),
        (3, 0, false),
        (4, 1, false),
        (5, 1, false),
        (0, 5, false),
        (2, 2, true),
        (4, 1, true),
        (2, 3, false),
        (1, 8, true),
        (5, 6, true),
        (4, 0, true),
        (9, 0, false),
        (0, 9, true),
        (7, 6, false),
        (7, 8, true),
    ];
    for _ in 0..14 {
        ops.push((roll.below(8), roll.below(9), roll.below(2) == 0));
    }
    for (c, p, keep) in ops {
        let handle = |i: usize| {
            all.get(i).copied().unwrap_or(Entity {
                index: 2,
                generation: 1,
            })
        };
        let child = handle(c);
        let parent = (p != 8).then(|| handle(p));
        push(word(Some(child)));
        push(word(parent));
        push(keep as u64);
        sim.reset_counters();
        let decision = sim.edit(|w| {
            if keep {
                w.set_parent_keep_world(child, parent)
            } else {
                w.set_parent(child, parent)
            }
        });
        let (code, named) = match decision {
            Ok(()) => (0, child),
            Err(ParentRefused::Dead(e)) => (1, e),
            Err(ParentRefused::ItsOwnParent(e)) => (2, e),
            Err(ParentRefused::Cycle { child, .. }) => (3, child),
            Err(ParentRefused::Singular { .. }) => (4, child),
            Err(ParentRefused::NotFinite { child }) => (5, child),
            _ => unreachable!(),
        };
        push(code);
        push(word(Some(named)));
        push(sim.hier_work().broken);
        let w = sim.world();
        for e in all.iter().copied() {
            push(word(w.parent(e)));
            push(packed(w.children(e)));
            push(packed(w.descendants(e)));
            push(w.pose_epoch(e) as u64);
        }
        let e = all[c % 8];
        let local = w.require::<Transform>(e).0;
        let mut data = [0u32; 24];
        let row = w.require::<WorldPose>(e);
        let pose = w.admit_world_pose(e, &row);
        data[..10].copy_from_slice(&pose_words(pose));
        if let Some(matrix) = w.get::<WorldMatrix>(e) {
            data[10] = 1;
            for (j, col) in matrix.0.iter().enumerate() {
                for i in 0..3 {
                    data[11 + j * 3 + i] = if col[i].is_nan() {
                        0x7fc00000
                    } else {
                        col[i].to_bits()
                    };
                }
            }
        }
        push(word(Some(e)));
        for pair in pose_words(local)
            .chunks_exact(2)
            .chain(data.chunks_exact(2))
        {
            push(pair[0] as u64 | (pair[1] as u64) << 32);
        }
    }
}
