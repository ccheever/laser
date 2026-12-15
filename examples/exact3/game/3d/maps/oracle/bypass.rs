fn check_maps() {
    assert_eq!(k::g3_model_draw_text(&[],&[],&[],&mut [],&mut [],&mut []).unwrap(),u32::MAX);
    assert_eq!(k::g3_model_draw_begin(false,true,true,true).unwrap(),2);
    assert_eq!(k::g3_model_draw_capacity(19,25,3).unwrap().count,50);
    assert_eq!(k::g3_model_draw_register(true,true,44).unwrap().op,3);
    assert_eq!(k::g3_model_draw_pool(3,2,1,4).unwrap().generation,9);
    assert!(k::g3_model_draw_table(true,&mut [0;6]).unwrap());
    assert!(k::g3_model_draw_cube(&mut [0;216],&mut [0;72]).unwrap());
    assert_eq!(k::g3_model_draw(&[0;26],&[],&[],&mut [0;6]).unwrap().detail,1);
    let owner=k::g3_model_draw_owner(64u64<<56,7).unwrap();
    assert_eq!(owner.detail,7);
    assert_eq!(k::g3_model_draw_report(&owner,0,true,true,false,false).unwrap().status,44);
    assert_eq!(k::g3_model_draw_box(false,false,&[],&[],&[],&mut []).unwrap(),2);
    assert!(k::g3_map_placeholder(&mut [0;128]).unwrap());
    assert_eq!(k::g3_map_scene(false,3).unwrap().status,2);
    assert_eq!(k::g3_map_record(&[],false,42).unwrap().status,1);
    assert_eq!(k::g3_map_frame(true,&[],&mut [],&mut [],&mut []).unwrap().status,10);
}
