// Included inside hier::affine only for the two disposable call checks.
#[test]
fn pose_adapter_calls() {
    use crate::{
        data::{self, Data, Reader},
        Game, Identity, Input, Read, Registration, Sim, Transform,
    };
    struct Empty;
    impl Game for Empty {
        type Args = ();
        fn registration() -> Registration {
            Registration::new()
        }
        fn setup(_: &mut World, _: &()) {}
        fn tick(_: &mut World, _: &Input, _: &()) {}
    }
    // Clear the trace before evaluating each expression. A hit in another
    // entry, or in process initialization, cannot satisfy this expectation.
    macro_rules! watch {
        ($expr:expr, $($entry:ident),+) => {{
            crate::gc::CALLS.with_borrow_mut(|v| v.clear());
            let answer = $expr;
            crate::gc::CALLS.with_borrow(|v| {
                $(println!("pose-call {} {} {}", stringify!($expr).replace(char::is_whitespace, ""),
                           stringify!($entry), v.contains(&stringify!($entry)));)+
            });
            answer
        }};
    }
    watch!(crate::list(), gc_list, gc_pose_column_id, gc_pose_list_id);
    let mut sim = watch!(
        Sim::new::<Empty>((), 1, Identity::default()).unwrap(),
        gc_pose_bind_fallback
    );
    let (a, b) = sim.edit(|w| {
        let a = w.spawn(Transform(Pose::IDENTITY));
        let b = w.spawn(Transform(Pose::IDENTITY));
        w.set_parent(b, Some(a)).unwrap();
        (a, b)
    });
    let world = &sim.world;
    let h = &world.hier;
    let row = WorldPose(Pose::IDENTITY);
    let read = Read {
        world,
        epochs: &sim.epochs,
        recorder: None,
    };
    watch!(world.pose_admissions(), gc_world_pose_admissions);
    watch!(
        world.admit_world_pose(a.index, &row),
        gc_pose_needs_slot,
        gc_pose_admit
    );
    watch!(
        read.admit_pose_slot(a.index, &row),
        gc_read_admit_pose_slot,
        gc_pose_admit
    );
    watch!(
        read.admit_world_pose(a, &row),
        gc_read_admit_world_pose,
        gc_pose_admit
    );
    watch!(finite(row.0), gc_pose_is_finite);
    let m = watch!(ROOT.affine(), gc_pose_affine);
    watch!(m.columns(), gc_pose_columns);
    watch!(m.mul(m), gc_pose_mul);
    watch!(m.finite(), gc_pose_matrix_finite);
    watch!(m.invertible(h), gc_pose_invertible);
    watch!(m.inverse(h), gc_pose_inverse);
    watch!(m.nearest(h), gc_pose_nearest);
    watch!(
        ROOT.child(Some(row.0), h, false),
        gc_pose_child,
        gc_pose_compositions
    );
    watch!(
        Frame::stored(world, Some(b)),
        gc_pose_stored_request,
        gc_pose_stored_refusal,
        gc_pose_stored
    );
    macro_rules! wrapper {
        ($t:ident, $enc:ident, $dec:ident) => {{
            let value = watch!($t::default(), gc_pose_default);
            assert!(watch!($t(row.0) == value, gc_pose_equal));
            watch!($t::about(), gc_pose_descriptor);
            watch!($t::shape(), gc_pose_descriptor);
            let bytes = watch!(data::encode(&$t(row.0)), gc_pose_descriptor, $enc);
            watch!(
                $t::decode(&mut Reader::new(&bytes)).unwrap(),
                gc_pose_descriptor,
                $dec
            );
            watch!(
                $t::skip(&mut Reader::new(&bytes)).unwrap(),
                gc_pose_descriptor,
                gc_data_skip_pose
            );
        }};
    }
    wrapper!(
        Transform,
        gc_data_encode_transform,
        gc_data_decode_transform
    );
    wrapper!(
        WorldPose,
        gc_data_encode_world_pose,
        gc_data_decode_world_pose
    );
}
