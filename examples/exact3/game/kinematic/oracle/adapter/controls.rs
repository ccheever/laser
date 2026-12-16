// Additional ABI coverage, kept separate from the unmodified crate suites.
#[test]
fn abi_helpers() {
    use laser_k::*;
    assert_eq!(kin_deeper(2.,1.,9,0).unwrap(),-1);
    let mut order=[0;3];
    assert!(kin_walk_each(&[9,1,1],&mut order,false).unwrap());
    assert_eq!(order,[1,2,0]);
    assert_eq!(kin_unique(&[9,1,1],&mut order).unwrap(),2);
    assert_eq!(&order[..2],&[1,0]);
    let zero=GMV3::default();
    let x=GMV3{x:1.,..zero};
    let y=GMV3{y:1.,..zero};
    assert_eq!(kin_restore(true,false,false,false,false,false,false).unwrap(),15);
    assert_eq!(kin_register(5,true,true).unwrap(),3);
    assert_eq!(kin_phase(true,false).unwrap(),-1);
    assert!(!kin_refresh(true,false,false).unwrap());
    assert!(kin_seen(false,true,true).unwrap());
    assert_eq!(kin_far(GMV3{z:-8.,..x}).unwrap(),8.);
    assert_eq!(kin_level(y).unwrap(),zero);
    assert_eq!(kin_toward(-1.,0.).unwrap(),(-1f32).next_up());
    assert_eq!(kin_flat(y,y).unwrap(),zero);
    assert_eq!(kin_turned(x,y,zero).unwrap(),x);
    assert!(!kin_makes(0.5,0.5,false).unwrap());
    let mut code=[0;5];
    assert_eq!(kin_reason_code(327,&mut code).unwrap(),5);
    assert_eq!(&code,b"E0327");
    assert_eq!(kin_out(2.,1.,1.,0).unwrap(),2);
    assert!(!kin_ease(zero,1.,1./64.,false).unwrap());
    assert_eq!(kin_grow(0.,2.,0.5,zero,zero).unwrap(),2.5);
    let unit=GMV3{x:1.,y:1.,z:1.};
    assert_eq!(kin_anchor(x,zero,unit,GMQuat{w:1.,..Default::default()}).unwrap(),x);
    assert_eq!(kin_motion(25).unwrap().x,-0.05);
    let (a,b,expected)=DIGEST;
    assert_eq!(kin_digest(a,b).unwrap(),expected);
    assert_eq!(kinematic_digest(a,b).unwrap(),expected);
}
