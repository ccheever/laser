mod stage_columns {
    use super::*;

    #[derive(Clone, Copy, Data)]
    struct Wind(u32);
    #[derive(Clone, Copy, Data)]
    struct Weight(u64);
    #[derive(Clone, Copy, Data)]
    struct Stable(bool);
    #[derive(Clone, Copy, Data)]
    struct Label(u8);

    components! { saved: [Wind, Weight, Stable], engine_saved: [Label] }

    struct Columns;
    impl Game for Columns {
        type Args = ();
        fn registration() -> Registration {
            Registration::new().list(list())
        }
        fn setup(_: &mut World, _: &()) {}
        fn tick(_: &mut World, _: &Input, _: &()) {}
    }

    #[test]
    fn game_saved_columns_at_noncontiguous_slots() {
        let mut sim = Sim::new::<Columns>((), 7, Identity::default()).unwrap();
        sim.edit(|w| {
            let mut batch = w.staging(3).unwrap();
            let mut seed = 97383_u64;
            for _ in 0..48 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                assert_eq!(batch.stage(seed, u32::MAX, &[]), Err(Unstaged::Column(seed)));
            }
            for id in [0, u64::MAX, WorldPose::ID, Label::ID] {
                assert_eq!(batch.stage(id, u32::MAX, &[]), Err(Unstaged::Column(id)));
            }
            for column in exact_game_core::list().columns.iter().chain(list().columns) {
                let id = column.id;
                if column.writer == By::Engine {
                    assert_eq!(batch.stage(id, 0, &[]), Err(Unstaged::Column(id)));
                } else {
                    assert!(matches!(batch.stage(id, 0, &[]), Err(Unstaged::Row(_))));
                }
                for neighbor in [id.wrapping_add(1), id.wrapping_sub(1)] {
                    assert_eq!(batch.stage(neighbor, 1, &[]), Err(Unstaged::Column(neighbor)));
                }
            }
            batch.stage(Weight::ID, 2, &encode(&Weight(1 << 47))).unwrap();
            batch.stage(Wind::ID, 2, &encode(&Wind(13))).unwrap();
            batch.stage(Stable::ID, 1, &encode(&Stable(true))).unwrap();
            batch.stage(Transform::ID, 0, &encode(&at(3.0))).unwrap();
            let made = batch.commit();
            assert_eq!(w.require::<Weight>(made[2]).0, 1 << 47);
            assert_eq!(w.require::<Wind>(made[2]).0, 13);
            assert!(w.require::<Stable>(made[1]).0);
            assert_eq!(*w.require::<Transform>(made[0]), at(3.0));
        });
    }
}
