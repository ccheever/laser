fn check_producer(){
    assert_eq!(k::g3_solids_inject(0,47).unwrap(),1<<47);
    assert!(k::g3_solids_fault(1,0,true).unwrap());
    assert_eq!(k::g3_solids_fault_text(4,b"",false,&mut [0;64],&mut [0;64]).unwrap().status,2);
}
