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
    let mut identity=x.clone();
    identity[12]^=1;
    assert_eq!(first_difference(&x,&identity).unwrap().unwrap().section,Section::Identity);
    let mut y=x.clone();
    *y.last_mut().unwrap()=2;
    let d=first_difference(&x,&y).unwrap().unwrap();
    assert_eq!(d.section,Section::Capability("c".into()));
    assert_eq!((d.a.as_str(),d.b.as_str()),("byte 0 = 0x01","byte 0 = 0x02"));
    let plain=a.save();
    a.held_moves().push(InputEvent{at:Tick(1),player:Player(0),kind:InputKind::Pointer(Pointer{
        position:[9,0],view_size:[64,64],view:0,phase:PointerPhase::Move,ray:None})});
    let changed=first_difference(&plain,&a.save()).unwrap().unwrap();
    assert_eq!(changed.section,Section::Input);
    assert_eq!(changed.a,"absent");
    a.held_moves().clear();
    a.edit(|w|{w.despawn(entity);});
    assert_eq!(a.first_difference(&b).unwrap().unwrap().section,Section::Allocator);
}
