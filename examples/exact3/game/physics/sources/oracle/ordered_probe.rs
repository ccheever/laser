use super::{bridge,Pose,Vec3};
// This tests the ordered-index predicate, after the Data layer has
// decoded fields. The byte codec still belongs to the Rust oracle.
pub(super) fn ordered_probe() {
    use exact_game_core::Entity;
    use exact_game_physics_sources::*;
    use rigid::Accepted;
    let mut pool = Vec::new();
    let heights = Heights::read(Vec3::ZERO, 1., [0, 0], [1, 1], |_| 0.);
    for i in 0..32u32 {
        let owner = Entity {
            index: i / 2,
            generation: 1 + i % 2,
        };
        let binding = Binding {
            collider: owner,
            root: None,
            on: 1,
            touches: 1,
            friction: 0.,
            restitution: 0.,
        };
        let motion = SourceMotion::Fixed;
        let src = rigid::RigidHeights {
            binding,
            motion,
            heights: &heights,
        };
        let (receipt, _) = Receipt::revise_input(
            &Input::HeightSource(&src),
            owner,
            None,
            &mut Budget::new(1000, 1 << 20),
            &mut |_| {},
        )
        .unwrap();
        pool.push(Kept {
            receipt,
            binding: binding.into(),
            motion,
            slots: Slots::default(),
        });
    }
    let key = |e: Entity| (u64::from(e.index) << 32) | u64::from(e.generation);
    let mut seed = 0x511cb072u32;
    let mut counts = [0u32; 2];
    for case in 0..1_000_000u32 {
        let mut draw = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed
        };
        let n = (draw() >> 30) + 1;
        let mut rows = Vec::new();
        for _ in 0..n {
            let mut row = pool[(draw() >> 27) as usize].clone();
            row.binding.touches = case;
            let bits = draw();
            if bits >> 29 == 0 {
                row.binding.collider.generation ^= 1;
            }
            if (bits >> 24) & 7 == 1 {
                let mut pose = Pose::IDENTITY;
                pose.translation.x = if bits & 1 == 0 { f32::INFINITY } else { -1.25 };
                row.motion = SourceMotion::Jump {
                    previous: None,
                    current: pose,
                };
            }
            rows.push(row);
        }
        let mut previous = None;
        let mut whole = true;
        let mut phased = true;
        for row in &rows {
            let owner = key(row.binding.collider);
            let receipt = key(row.receipt.owner());
            let ok = row.motion.check(row.binding.collider).is_ok();
            let args = (previous.is_some(), previous.unwrap_or(0));
            whole &= bridge::ps_saved(args.0, args.1, owner, receipt, ok, true).unwrap();
            let mut stage = 0;
            for _ in 0..4 {
                stage =
                    bridge::ps_validate(stage, args.0, args.1, owner, receipt, stage != 2 || ok)
                        .unwrap();
                if stage == 0 {
                    break;
                }
            }
            phased &= stage == 4;
            previous = Some(owner);
        }
        let mut state=[0;3];
        let mut receipt=0;
        let mut valid=true;
        let walked=loop {
            let row=&rows[state[0] as usize];
            let id=row.binding.collider;
            match bridge::ps_saved_step(n.into(),key(id),receipt,valid,&mut state).unwrap(){
                0=>break false,
                1=>receipt=key(row.receipt.owner()),
                2=>valid=row.motion.check(id).is_ok(),
                3=>valid=true, // Generated slots are empty.
                4=>break true,
                5=>continue,
                _=>unreachable!(),
            }
        };
        let data = exact_game_data::encode(&Obstacles::new(rows));
        let rust = exact_game_data::decode::<Obstacles>(&data).is_ok();
        if (whole, phased, walked) != (rust, rust, rust) {
            panic!("index mismatch at {case}, seed {seed}, Rust {rust}, K {whole} {phased} {walked}, input {data:?}");
        }
        counts[rust as usize] += 1;
    }
    println!("ordered index accepted {} refused {}", counts[1], counts[0]);
}
