// This file is a child module of a scratch copy of the stock library and
// of the substituted library. The same cases call otherwise private helpers.
use super::*;
use exact_game_core::*;
use exact_game_core::math::Vec3;
mod exact;
mod readings;

struct Empty;
impl Game for Empty {
    type Args=();
    fn registration()->Registration { Registration::new() }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

#[test]
fn private_grid_operations() {
    let mut sim=Sim::new::<Empty>((),1,Identity::default()).unwrap();
    let index=index::Index::new(2.,8,false);
    assert_eq!(index.cell(-0.25),-1);
    let bounds=([-1;3],[1;3]);
    assert_eq!(search::cube([0;3],1),bounds);
    assert_eq!(search::volume(bounds),27);
    assert!(search::inside(&[1;3],bounds));
    assert_eq!(search::within(bounds,([0;3],[2;3])),Some(([0;3],[1;3])));
    assert!(cells::dense(4100,1));
    assert!(!cells::dense(4101,1));
    sim.edit(|w|{
        let mut v=query::View::new(w,&index);
        v.occupied=Some(bounds);
        assert_eq!(v.ring_size([0;3],1),26);
    });
    let b=Aabb{min:Vec3::ZERO,max:Vec3::splat(1.)};
    assert!(b.contains(&b));
    assert_eq!(shape::reach(&[0.;3],&[1.;3],[2.;3],false),(3.,12.));
    assert_eq!(shape::gap(&[0.;3],&[1.;3],[2.;3],false),3.);
    assert_eq!(exact::diff(1.,-2.),exact::Big::of(3.));
    assert!(readings::header().starts_with("# Read "));
}
