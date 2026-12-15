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
}
