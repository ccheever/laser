use exact_game_id_pass::*;
use exact_gpu_device::{encode, Handle};

#[test]
fn cpu_frame() {
    let spec = IdTargetSpec {
        width: 4001, height: 197, texture: Handle::new(23,83),
        view: Handle::new(1050,42), readback_id: u64::MAX-42,
    };
    let frame = build_id_readback_frame(spec, vec![], vec![42,0,255,13,8]);
    assert_eq!(encode(&frame).as_slice(), EXPECTED_FRAME);
}

#[test]
fn abi_helpers() {
    use laser_k::*;
    assert_eq!(idp_registration(0,1).unwrap().tag,9);
    let mut text=[0;64];
    let n=idp_geometry_message(9,&mut text).unwrap();
    assert_eq!(&text[..n as usize],b"alpha mask byte length mismatch");
    let mut ranges=[0;5];
    assert_eq!(idp_reserve(&mut ranges,9,1,0,1).unwrap(),0);
    assert_eq!(idp_register(&mut ranges,b"x",b"x").unwrap(),9);
    assert_eq!(idp_get(&[],9).unwrap(),u32::MAX);
    let mut row=[0;4];
    let mut key=[0;9];
    assert_eq!(idp_record(&mut row,&mut key,0,9,0,2,1,&[],false).unwrap(),9);
    assert_eq!(row,[9,0,0,9]);
    assert_eq!(idp_translucent(&row,0).unwrap(),0);
    let request=idp_predicate(&row,IdpPredicate::default(),false).unwrap();
    assert_eq!((request.request,request.slot),(1,0));
    assert_eq!(idp_predicate(&row,request,true).unwrap().request,2);
    let mut rgba=[0;8];
    assert_eq!(idp_unpack(&[1,0,0,255,0,2,0,0,255,0],&mut rgba,5,1).unwrap(),8);
    assert_eq!(rgba,[1,0,0,255,2,0,0,255]);
    assert_eq!(idp_visibility(2,false,true,false).unwrap(),3);
    assert!(!idp_viewport(10,10,10,9).unwrap());
    let mut words=[0;24];
    assert_eq!(idp_uniform(&[0;16],255,0,&mut words).unwrap(),96);
    assert_eq!(words[16],1f32.to_bits());
    assert_eq!(idp_bytes(&[0x04030201],&mut rgba,2).unwrap(),6);
    assert_eq!(&rgba[2..6],&[1,2,3,4]);
}
