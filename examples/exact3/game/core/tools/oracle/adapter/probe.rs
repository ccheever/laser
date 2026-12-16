use exact_game_core::*;

#[test]
fn capability_and_allocator() {
    let mut a=Sim::new::<tools::Meter>((),3,Identity::default()).unwrap();
    let mut b=Sim::new::<tools::Meter>((),3,Identity::default()).unwrap();
    let entity=Entity{index:0,generation:0};
    b.edit(|w| w.require_mut::<tools::Gauge>(entity).peak=4);
    let d=a.first_difference(&b).unwrap().unwrap();
    assert_eq!(d.section,Section::Component(tools::Gauge::ID));
    assert_eq!(d.entity,Some(entity));
    assert_eq!(d.field,[1]);
    assert!(d.describe(&tools::Meter::registration()).contains("peak"));
    assert_eq!(a.first_difference_except(&b,&[tools::Gauge::ID]).unwrap(),None);
    let mut x=a.save();
    assert_eq!(x.split_off(x.len()-4),[0;4]);
    x.extend_from_slice(&[1,0,0,0,1,0,0,0,b'c',1,0,0,0,1]);
    let mut y=x.clone();
    *y.last_mut().unwrap()=2;
    let d=first_difference(&x,&y).unwrap().unwrap();
    assert_eq!(d.section,Section::Capability("c".into()));
    assert_eq!((d.a.as_str(),d.b.as_str()),("byte 0 = 0x01","byte 0 = 0x02"));
    a.edit(|w|{w.despawn(entity);});
    assert_eq!(a.first_difference(&b).unwrap().unwrap().section,Section::Allocator);
}
