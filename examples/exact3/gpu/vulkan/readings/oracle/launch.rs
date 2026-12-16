// Only the observation boundary is simulated. The original launch, adapter,
// load and thermal policy and matched entry run in this process.
use std::{
    cell::RefCell,
    path::Path,
    time::{Duration, Instant},
};
#[derive(Default)]
struct Scene {
    mode: u64,
    load: [f64; 3],
    heat: [u32; 2],
    unread: bool,
    wrong: bool,
    events: Vec<[u64; 2]>,
}
thread_local! {static TRACE:RefCell<Scene>=RefCell::default();}
fn event(op: u64, value: u64) {
    TRACE.with_borrow_mut(|s| s.events.push([op, value]));
}
fn mode() -> u64 {
    TRACE.with_borrow(|s| s.mode)
}
fn load() -> [f64; 3] {
    let x = TRACE.with_borrow_mut(|s| {
        let x = s.load[0];
        s.load.rotate_left(1);
        x
    });
    event(10, x.to_bits());
    [x, 0., 0.]
}
fn thermal_status() -> u32 {
    let t = TRACE.with_borrow_mut(|s| {
        let t = s.heat[0];
        s.heat.rotate_left(1);
        t
    });
    event(1, t as u64);
    t
}
fn sleep(d: Duration) {
    assert_eq!(d.as_secs(), 300);
    event(11, 0)
}
fn exit(code: i32) -> ! {
    std::panic::panic_any(code)
}
macro_rules! println {
    ($fmt:literal $(,$($arg:tt)*)?) => {{
        if $fmt.starts_with("launch\t") || $fmt.starts_with("# adapter\t") {
            event(30, 0)
        }
    }};
}
struct Device;
type VulkanDevice = Device;
impl Device {
    fn new(_: ()) -> Result<Self, ()> {
        event(12, 0);
        Ok(Device)
    }
    fn check_manifest(_: &[u8]) -> Result<(), ()> {
        event(3, 0);
        Ok(())
    }
    fn register_manifest(&mut self, _: &[u8]) -> Result<(), ()> {
        event(15, 0);
        Ok(())
    }
    fn pipeline_cache(&self) -> Cache {
        let loaded = (mode() == 1) ^ TRACE.with_borrow(|s| s.wrong);
        event(17, loaded as _);
        Cache {
            loaded,
            refusal: (),
        }
    }
    fn unread_warm_launch(&self) -> Option<u32> {
        let x = TRACE.with_borrow(|s| s.unread);
        event(18, x as _);
        x.then_some(1)
    }
    fn save_pipeline_cache(&self) -> Result<Vec<u8>, ()> {
        event(19, 0);
        Ok(vec![7])
    }
}
struct Cache {
    loaded: bool,
    refusal: (),
}
impl Drop for Device {
    fn drop(&mut self) {
        event(23, 0)
    }
}
struct VulkanAdapter;
impl VulkanAdapter {
    fn select(_: (), _: Option<()>) -> Result<Self, ()> {
        event(25, 0);
        Ok(Self)
    }
    fn name(&self) -> String {
        "native".into()
    }
}
impl Drop for VulkanAdapter {
    fn drop(&mut self) {
        event(26, 0)
    }
}
struct Found {
    name: String,
}
mod exact_gpu_wgpu {
    pub fn find_adapter() -> Option<super::Found> {
        super::event(27, 0);
        Some(super::Found {
            name: "reference".into(),
        })
    }
}
mod pollster {
    pub fn block_on<T>(x: T) -> T {
        x
    }
}
fn oracle() -> Device {
    event(14, 0);
    Device
}
fn frame(p: &str) {
    assert!(p.ends_with(if mode() == 2 { ".wgpu" } else { ".vulkan" }));
    event(9, 0)
}
mod ffi {
    pub fn warm(_: &[u8]) -> Result<super::Device, ()> {
        super::event(13, 0);
        Ok(super::Device)
    }
}
mod blocks {
    pub fn first(_: &mut super::Device, _: &()) -> super::Duration {
        super::event(16, 0);
        super::Duration::ZERO
    }
}
struct Entry {
    modules: Vec<Vec<u32>>,
}
mod exact_gpu_manifest {
    pub fn decode_vulkan_manifest(_: &[u8]) -> Result<Vec<super::Entry>, ()> {
        super::event(8, 0);
        Ok(vec![])
    }
}
mod fs {
    pub fn read<P: AsRef<super::Path>>(p: P) -> Result<Vec<u8>, ()> {
        if super::mode() == 5 && std::env::var_os("QUAD_PATH").is_some() {
            use std::os::unix::ffi::OsStrExt;
            std::println!("{:?}", p.as_ref().as_os_str().as_bytes());
        }
        super::event(
            if p.as_ref().ends_with("quad.vulkan") {
                29
            } else {
                2
            },
            0,
        );
        Ok(vec![])
    }
}
mod quads {
    pub fn check(_: &mut super::Device, _: &[u8]) {
        super::event(28, 0)
    }
}
mod private {
    use super::*;
    pub struct Dir;
    pub struct File;
    impl Drop for Dir {
        fn drop(&mut self) {
            event(24, 0)
        }
    }
    impl Drop for File {
        fn drop(&mut self) {
            event(7, 0)
        }
    }
    impl std::io::Write for File {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            event(21, 0);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    pub fn directory(_: &Path, create: bool) -> Result<Dir, ()> {
        assert_eq!(create, mode() == 0);
        event(4, 0);
        Ok(Dir)
    }
    pub fn saved(_: &Dir, name: &str, write: bool) -> Result<File, ()> {
        assert!(name.ends_with(".cache"));
        event(if write { 20 } else { 5 }, 0);
        Ok(File)
    }
}
fn read_saved_pipeline_cache(_: &private::File) -> Result<Vec<u8>, ()> {
    event(6, 0);
    Ok(vec![])
}
include!("runner.in");

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    if std::env::var_os("QUAD_PATH").is_some() {
        TRACE.with_borrow_mut(|s| s.mode = 5);
        matched();
        return;
    }
    for (m, name) in ["cold", "warm", "wgpu", "adapter", "wgpu-adapter", "matched"]
        .into_iter()
        .enumerate()
    {
        for seed in 0..12 {
            let process = seed % 3;
            let mut scene = Scene {
                mode: m as _,
                load: [40., 40., 40.],
                ..Default::default()
            };
            match seed {
                1 => scene.load = [41., 40., 40.],
                2 => scene.load = [41., 41., 0.],
                3 => scene.load = [40., 40.0001, 0.],
                4 => scene.heat = [2, 0],
                5 => scene.heat = [1, 2],
                6 => scene.unread = true,
                7 => scene.wrong = true,
                8 => scene.load = [41., 1., 41.],
                9 => scene.heat = [u32::MAX, 0],
                10 => scene.load = [f64::NAN, 0., 0.],
                _ => (),
            }
            TRACE.set(scene);
            let status = std::panic::catch_unwind(|| match m {
                0..=2 => launch(name, process),
                3..=4 => adapter(name, process),
                _ => matched(),
            })
            .err()
            .map_or(0, |p| {
                if let Some(code) = p.downcast_ref::<i32>() {
                    return *code;
                }
                assert!(
                    seed == 7
                        && m < 2
                        && p.downcast_ref::<String>()
                            .unwrap()
                            .contains("a warm launch begins with the saved cache")
                );
                1
            });
            TRACE.with_borrow(|s| std::println!("[{m},{process},{status},{:?}]", s.events));
        }
    }
}
