fn check_producer(){
    assert_eq!(k::g3_solids_inject(0,47).unwrap(),1<<47);
    assert!(k::g3_solids_fault(1,0,true).unwrap());
    assert_eq!(k::g3_solids_fault_text(4,b"",false,&mut [0;64],&mut [0;64]).unwrap().status,2);
    let mut state=[0;11];
    assert!(k::g3_solids_new(&mut state).unwrap());
    assert!(k::g3_solids_open(false).unwrap());
    assert_eq!(k::g3_solids_config(1,0,&mut state).unwrap(),1);
    assert_eq!(k::g3_solids_shadows(&k::g3_shadows_new().unwrap()).unwrap(),1);
    assert_eq!(k::g3_solids_shape(&[],&[],&mut state).unwrap().status,2);
    assert_eq!(k::g3_solids_material(&k::g3_material_new(0,0,0).unwrap(),&mut []).unwrap(),u32::MAX);
    assert_eq!(k::g3_solids_fit(0,&[],false,&mut []).unwrap().status,1);
    assert_eq!(k::g3_solids_forget_view(1,false,&mut []).unwrap(),u32::MAX);
    assert_eq!(k::g3_solids_fit_flags(0,true,true,true).unwrap(),7);
    assert!(k::g3_solids_toward(&[0;3],&mut [0;3]).unwrap());
    assert_eq!(k::g3_solids_publish_fit(23,1,false,false,&[],&mut []).unwrap(),u32::MAX);
}
