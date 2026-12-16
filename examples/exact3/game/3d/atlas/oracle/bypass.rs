fn check_atlas(){
    let c=k::g3_atlas_config().unwrap();
    assert_eq!(c.tile_size,256);
    assert_eq!(k::g3_atlas_set(&c,0,512).unwrap().atlas_size,512);
    assert_eq!(k::g3_atlas_validate(&c,false).unwrap(),5);
    assert_eq!(k::g3_atlas_limit().unwrap(),0x3fb2b8c2);
    assert_eq!(k::g3_atlas_seed(true,1).unwrap().tag,2);
    let w=k::G3LocalShadowWork{tiles_allocated:6,dropped_shadowed_lights:3};
    assert_eq!(k::g3_atlas_work(true,w).unwrap().tiles_allocated,6);
    assert_ne!(k::g3_local_shadow_list(0).unwrap(),0);
    assert_eq!(k::g3_atlas_name(2,&mut [0;32]).unwrap(),11);
    assert_eq!(k::g3_atlas_register(&c,0,0,0).unwrap().op,19);
    assert_eq!(k::g3_atlas_text(&[],&[],1,0,&mut [],&mut []).unwrap(),u32::MAX);
    assert_eq!(k::g3_atlas_sync(&[],&[],&[],0,false,false,0,&mut []).unwrap(),3);
    assert!(k::g3_atlas_visit(&[1;25],false,1,2).unwrap());
    assert_eq!(k::g3_atlas_pose(&[0;25],1,0,1,&[],&mut [0;16]).unwrap(),2);
    assert_eq!(k::g3_atlas_frame(false,b"x",b"y").unwrap(),16);
    assert_eq!(k::g3_local_shadows_fit(&c,&[],&[],&mut [],&mut [],&mut []).unwrap().tiles_allocated,u32::MAX);
}
