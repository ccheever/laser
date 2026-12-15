#[cfg(test)]
#[test]
fn port_defaults() {
    use super::ground::Ground;
    use exact_game_core::{Capability, Cost, Game, Identity, Input as Tick, Sim};
    use std::fmt::Write;
    struct Scene;
    impl Game for Scene {
        type Args = ();
        fn registration() -> Registration {
            register(Registration::new())
        }
        fn setup(w: &mut World, _: &()) {
            super::initialize(w, None);
        }
        fn tick(_: &mut World, _: &Tick, _: &()) {}
    }
    let mut sim = Sim::new::<Scene>((), 0, Identity::default()).unwrap();
    let mut text = String::new();
    let dim = if super::SOURCE_PLANAR { 2 } else { 3 };
    sim.edit(|w|{
        let k=w.capability::<Kernel>();
        let Cost::Bytes(cost)=k.checkpoint_cost() else{unreachable!()};
        let unit=k.checkpoint().is::<()>();
        let title=k.name();
        let succeeded=step(w,&mut [],&mut Budget::new(4096,1<<20)).is_ok();
        let mask=if super::SOURCE_PLANAR {u32::from(w.try_resource::<TileObstacles>().is_some())} else {3*u32::from(w.try_resource::<Obstacles>().is_some())};
        writeln!(text,"pub fn test_ps_kernel_{dim}d() -> bool:\n\tif ps_register({})!={mask}: return false\n\tif ps_kernel(0)!={} or ps_kernel(1)!={cost} or (ps_kernel(2)==1)!={unit}: return false\n\treturn (ps_tick(phase: 2, ok: true, terrain_error: false)==3)=={succeeded}",super::SOURCE_PLANAR,u32::from(title=="rigid sources")).unwrap();
        let mut ground=();
        let key=super::ManifoldKey{low_subshape:3,high_subshape:7,..Default::default()};
        let logical=ground.logical(key);
        let mut required=vec![5];
        ground.reopened(&[6,7],1,&mut required);
        let ordinary=ground.parts(Some(&[(1,2)]),[(3,7)].into_iter()).collect::<Vec<_>>();
        let rows=ground.map_rows(w,&[],&[],u64::MAX).unwrap();
        writeln!(text,"pub fn test_ps_hooks_{dim}d() -> bool:\n\tif ps_ground(invalid: false, moving: false)!={} or ps_persistent(false)!={}: return false\n\tif ps_depth(platform: false, depth: -3.25)!={}: return false\n\tif ps_empty(op: 0, value: 8)!={} or ps_empty(op: 1, value: 0xffffffffffffffff)!={rows}: return false\n\tif (ps_empty(op: 2, value: 0)!=0)!={} or (ps_empty(op: 3, value: 0)!=0)!={}: return false\n\tif ps_empty(op: 4, value: 0)!={} or ps_empty(op: 5, value: 0)!={}: return false\n\tif ps_empty(op: 6, value: 12884901895)!={}: return false\n\treturn ps_empty(op: 7, value: 0)=={} and ps_empty(op: 8, value: 0)=={}",ground.pending(),ground.persistent(key),ground.depth(key,-3.25),ground.scratch(),ground.swept(),ground.retry(),u32::from(ground.invalid(key)),u32::from(ground.surface_end(key).is_some()),(u64::from(logical.low_subshape)<<32)|u64::from(logical.high_subshape),u32::from(ordinary==[(3,7)]),u32::from(required!=[5])).unwrap();
    });
    std::fs::write(
        std::path::Path::new(&std::env::var_os("PS_DEFAULTS").unwrap())
            .join(format!("defaults{dim}.lsrk")),
        text,
    )
    .unwrap();
}
