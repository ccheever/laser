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
    let mut index=[0;768];
    assert_eq!(idp_index_credit(&[],19).unwrap(),768);
    assert_eq!(idp_index(&mut index,0,19,3).unwrap(),768);
    assert_eq!(idp_get(&index,19).unwrap(),3);
    let mut rs=[0;5];
    assert_eq!(idp_reserve(&mut rs,19,1,0,1).unwrap(),0);
    let entry=idp_table_add(&mut rs,b"A",b"A",&mut [0;4],&mut [0;9],0,0,1,2,b"",true).unwrap();
    assert_eq!((entry.tag,entry.a),(0,19));
    let mut ops=[0;32];
    let initial=idp_frame_begin(3,false,true,&mut ops,&mut [0;11]).unwrap();
    let draw=idp_draw(initial.next,3,3,false).unwrap();
    let prepared=idp_prepare(&initial,&draw,0,&mut ops).unwrap();
    assert_eq!(idp_finish(&prepared,&mut ops).unwrap().commands,29);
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

#[test]
fn windowed_readback() {
    use exact_game_core::{Entity,Owner};
    let mut table=ProducerIdTable::new();
    let owner=Owner::Entity(Entity{index:7,generation:1});
    table.reserve_producer("large",1,10).unwrap();
    let id=table.register("large",owner.clone(),true).unwrap();
    let width=262147usize;
    let pitch=4*width+8;
    let mut bytes=vec![0;pitch*2];
    for pixel in [262143,262144,262146] {
        let at=pitch+pixel*4;
        bytes[at..at+4].copy_from_slice(&encode_id(id).unwrap());
    }
    bytes[pitch-8..pitch].fill(255);
    let image=IdBuffer::from_strided(width as u32,2,pitch,&bytes).unwrap();
    assert_eq!(image.pick(262144,1,&table).unwrap().unwrap().owner,owner);
    assert!(image.pick(262147,1,&table).unwrap().is_none());
    assert_eq!(image.pick_region(262144,1,u32::MAX,2,&table).unwrap(),vec![(owner.clone(),2)]);
    assert_eq!(image.coverage(&table).unwrap(),vec![(owner,ExactCoverage{
        visible_pixels:3,total_pixels:2*width as u64,bounds:[262143,1,262147,2]})]);
    let end=laser_k::idp_window(u32::MAX,4,laser_k::IdpRegion{x:1,y:1,w:u32::MAX,h:3},
        u64::from(u32::MAX)-1,u32::MAX).unwrap();
    assert_eq!((end.offset,end.count),(8589934591,1073741823));
}

#[test]
fn wire_frame(){
    use laser_k::*;
    let spec=IdpTargetSpec{width:4001,height:197,texture:23|(83<<32),view:1050|(42<<32),readback:u64::MAX-42};
    let src=encode(&exact_gpu_device::Frame{commands:vec![],bytes:vec![42,0,255,13,8]});
    let mut dst=vec![0;idp_readback_size(src.len() as u64).unwrap() as usize];
    let n=idp_build_id_readback_frame(&spec,&src,5,&mut dst).unwrap();
    assert_eq!(&dst[..n as usize],EXPECTED_FRAME);
}

#[test]
fn typed_frame(){
    use exact_gpu_device::Command;
    let spec=IdTargetSpec{width:0,height:u32::MAX,texture:Handle::new(2,3),
        view:Handle::new(4,5),readback_id:6};
    let payload=vec![8,0,11,255];
    let ptr=payload.as_ptr();
    let frame=build_id_readback_frame(spec,vec![Command::ReadTexture{texture:spec.texture,into:42}],payload);
    assert_eq!(frame.bytes.as_ptr(),ptr);
    assert_eq!(frame.commands.len(),6);
    assert!(matches!(frame.commands[3],Command::ReadTexture{into:42,..}));
    assert!(matches!(frame.commands[5],Command::ReadTexture{into:6,..}));
}
