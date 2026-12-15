// Extra public calls shared by the stock and instrumented scratch workspaces.
use exact_game_physics_core::{wide, Batches, math};
use exact_game_math::Vec3;

#[test]
fn entry_boundaries() {
    let mut b = Batches::default();
    assert!(b.is_empty());
    b.colour(1, [(0, [Some(0), None])].into_iter());
    assert!(!b.is_empty());
    assert_eq!(b.batch(0), &[0]);
    assert!(std::panic::catch_unwind(|| b.batch(1)).is_err());
    let o = Vec3::new(0., 0., 0.);
    let x = Vec3::new(1., 0., 0.);
    let p = Vec3::new(2., 3., 4.);
    assert_eq!(wide::from_segment(p, [o, o]), p);
    assert_eq!(wide::from_segment(p, [o, x]), Vec3::new(1., 3., 4.));
    for f in [math::det_min, math::det_max, math::combine_restitution] {
        for args in [(f32::NAN, 0.), (0., f32::NAN)] {
            assert!(std::panic::catch_unwind(|| f(args.0, args.1)).is_err());
        }
    }
}

#[test]
fn read_impact_list() {
    use exact_game_data::{Data, Reader, encode};
    use exact_game_physics_core::Impacts;
    let mut words = [0u32; 13];
    words[0] = 1;
    words[5] = 1;
    words[12] = 1f32.to_bits();
    let bytes = words.map(u32::to_le_bytes).concat();
    let mut r = Reader::new(&bytes);
    let value = Impacts::decode(&mut r).unwrap();
    assert_eq!(encode(&value), bytes);
    assert_eq!(r.position(), bytes.len());
}

#[test]
fn boundary_keys(){
    use exact_game_physics_core::{boundary, Pair, EntityKey};
    let p=Pair{low:EntityKey{index:1,generation:2},high:EntityKey{index:3,generation:4}};
    let k=boundary::key(p,7,8);
    assert_eq!((k.low,k.high,k.low_subshape,k.high_subshape),(p.low,p.high,7,8));
    let t=boundary::touching(p);
    assert_eq!((t.low,t.high,t.low_subshape,t.high_subshape),(p.low,p.high,u32::MAX,0));
}
