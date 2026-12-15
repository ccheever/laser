fn check_sky(){
    assert_ne!(k::g3_bounce_list(0).unwrap(),0);
    assert_eq!(k::g3_bounce_name(1,&mut [0;42]).unwrap(),13);
    let mut dst=[255;128];
    assert_eq!(k::g3_bounce_encode(k::G3DiffuseBounce{patch_first:0},&[0;32],&mut dst).unwrap(),0);
    assert_eq!(dst,[0;128]);
    assert_eq!(k::g3_bounce_encode(k::G3DiffuseBounce{patch_first:1},&[0;32],&mut dst).unwrap(),3);
    assert_eq!(k::g3_bounce_sync(false,false,true).unwrap(),2);
    assert_eq!(k::g3_bounce_register(false,7).unwrap().op,21);
    assert!(k::g3_bounce_text(b"c += ambient * l[4].w;",b"",3,&mut [0;128],&mut [0;128]).unwrap()>50);
}
