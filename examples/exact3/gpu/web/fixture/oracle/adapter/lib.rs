use exact_gpu_device::*;
include!(concat!(env!("K_ABI"), "/gpu.rs"));

fn frame(make: impl Fn(&mut [u8]) -> Result<u64, ffi::LaserError>) -> Frame {
    let mut buf = vec![0; 8192];
    let n = make(&mut buf).unwrap();
    if n == u64::MAX - 1 {
        panic!("attempt to multiply with overflow");
    }
    if n == u64::MAX {
        panic!("recording exceeds K slice limit");
    }
    let size = usize::try_from(n).unwrap();
    if size == 0 {
        panic!("unknown acceptance case");
    }
    if size > buf.len() {
        buf.resize(size, 0);
        assert_eq!(make(&mut buf).unwrap(), size as u64);
    }
    decode(&buf[..size]).unwrap()
}
pub fn scene(g: u32) -> Frame {
    frame(|dst| ffi::wf_scene(g, dst))
}
pub fn scene_at(g: u32, surface: SurfaceId, size: Size, slot: u32) -> Frame {
    let make = if cfg!(debug_assertions) {
        ffi::wf_scene_at
    } else {
        ffi::wf_scene_wrapping
    };
    frame(|dst| make(g, surface.0, size.width, size.height, slot, dst))
}
pub fn case(g: u32, kind: u32, k: u32) -> Frame {
    frame(|dst| ffi::wf_case(g, kind, k, dst))
}
