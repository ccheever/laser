#[path = "tests/socket_scene/mod.rs"]
mod socket_scene;
use g3_native as k;
include!("socket_browser.rs");

#[test]
fn carried_frames() {
    let frames = socket_scene::light_frames();
    let wire: Vec<_> = frames.iter().map(exact_gpu_device::encode).collect();
    let bytes = browser(&frames);
    assert_eq!(wire.len(), 3);
    let n = wire.iter().map(Vec::len).max().unwrap();
    let mut dst = vec![0; bytes.len()];
    let q = k::g3_socket_frames(
        &wire[0], &wire[1], &wire[2], &mut vec![0; 2 * n + 1024], &mut vec![0; n], &mut dst,
    ).unwrap();
    assert_eq!((q.status,q.detail as usize,q.completed),(0,bytes.len(),3));
    assert_eq!(dst,bytes);
}
