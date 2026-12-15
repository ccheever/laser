fn check_sockets() {
    let joint = k::g3_at_joint_new(12, 3, 8, 4).unwrap();
    assert_eq!(joint.host, (12u64 << 32) | 3);
    let shifted = k::g3_at_joint_offset(&joint, 5).unwrap();
    assert_eq!(shifted.offset_pose, 5);
    assert_eq!(k::g3_at_joint_in_view(&shifted, 7).unwrap().view, 7);
    assert_eq!(k::g3_socket_words(2, true).unwrap(), 0x20000002);
    let mut out = [0; 64];
    assert_eq!(k::g3_socket_encode(&[], false, &mut out).unwrap(), 64);
    assert_eq!(out[51], 191);
    assert_ne!(k::g3_socket_list(0).unwrap(),0);
    assert_eq!(k::g3_socket_name(1,&mut [0;32]).unwrap(),7);
    let empty=[0.0;20];
    let mut result=[0.;20];
    assert_eq!(k::g3_socket_pose(9,1,2,false,true,&empty,&empty,&mut result).unwrap().completed,9);
    assert_eq!(k::g3_socket_evaluate(&empty,0,0,true,false,true,false,false,false,false,false).unwrap(),3);
    assert_eq!(k::g3_socket_node(&[],&[],&[],true).unwrap().status,9);
    assert_eq!(k::g3_socket_sample(0,1,2,3,4,5,true,&[]).unwrap().completed,0x3f800000);
    assert_eq!(k::g3_socket_matrix(&empty,&[],&[],0,&mut result).unwrap(),827);
    assert!(k::g3_socket_changed(&empty,&[],0,0).unwrap());
}
