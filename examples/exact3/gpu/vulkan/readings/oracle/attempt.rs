use std::cell::RefCell;
const UNQUALIFIED: i32 = 77;
#[derive(Default)]
struct Scene {
    seed: u64,
    args: Vec<String>,
    count: u64,
    uploads: u64,
    events: Vec<[u64; 5]>,
}
thread_local! {static S:RefCell<Scene>=RefCell::default();}
fn seed() -> u64 {
    S.with_borrow(|s| s.seed)
}
fn args() -> std::vec::IntoIter<String> {
    S.with_borrow(|s| s.args.clone().into_iter())
}
fn effect(op: u64, arg: u64, value: u64) {
    S.with_borrow_mut(|s| s.events.push([op, arg, value, 0, 0]))
}
fn exit(code: i32) -> ! {
    std::panic::panic_any(code)
}
fn row(text: String) {
    if let Some(n) = text.strip_prefix("complete ") {
        effect(16, n.parse().unwrap(), 0);
    }
    if text.contains(" upload encoders") {
        effect(
            27,
            text.split_whitespace()
                .rev()
                .nth(2)
                .unwrap()
                .parse()
                .unwrap(),
            0,
        );
    }
}
macro_rules! println {($($arg:tt)*)=>{row_output(format!($($arg)*))}}
use row as row_output;
struct VulkanDevice;
struct WgpuDevice;
struct Adapter {
    name: &'static str,
}
impl Drop for VulkanDevice {
    fn drop(&mut self) {
        effect(15, 0, 0)
    }
}
impl Drop for WgpuDevice {
    fn drop(&mut self) {
        effect(14, 0, 0)
    }
}
fn native() -> VulkanDevice {
    effect(1, 0, 0);
    VulkanDevice
}
fn oracle() -> WgpuDevice {
    effect(2, 0, 0);
    WgpuDevice
}
struct Counters {
    command_buffers: u64,
    queue_submissions: u64,
    completion_signals: u64,
}
impl VulkanDevice {
    fn adapter_identity(&self) -> bool {
        true
    }
    fn name(&self) -> &'static str {
        "x"
    }
    fn profile(&self) {}
    fn register_manifest(&mut self, _: &[u8]) -> Result<(), ()> {
        effect(4, 0, 0);
        Ok(())
    }
    fn reset_counters(&mut self) {
        S.with_borrow_mut(|s| s.count = 0);
        effect(19, 0, 0)
    }
    fn counters(&self) -> Counters {
        let n = S.with_borrow(|s| s.count);
        let mut values = [n; 3];
        if (10..13).contains(&seed()) {
            values[seed() as usize - 10] += 1;
        }
        S.with_borrow_mut(|s| s.events.push([21, 0, values[0], values[1], values[2]]));
        Counters {
            command_buffers: values[0],
            queue_submissions: values[1],
            completion_signals: values[2],
        }
    }
}
impl WgpuDevice {
    fn adapter_identity(&self) -> bool {
        S.with_borrow_mut(|s| {
            s.events
                .push([3, 0, (s.seed == 7) as u64, (s.seed == 8) as u64, 0])
        });
        seed() != 7
    }
    fn adapter(&self) -> Adapter {
        Adapter {
            name: if seed() == 8 { "y" } else { "x" },
        }
    }
    fn upload_encoders(&self) -> u64 {
        let (op, n) = S.with_borrow(|s| {
            (
                if s.events.last().unwrap()[0] == 22 {
                    23
                } else {
                    25
                },
                if s.seed == 13 && s.events.last().unwrap()[0] == 22 {
                    u64::MAX
                } else {
                    s.uploads
                },
            )
        });
        effect(op, 0, n);
        n
    }
}
mod fs {
    pub fn read(name: &str) -> Result<Vec<u8>, ()> {
        assert_eq!(name, "quad.exm");
        Ok(vec![])
    }
}
fn setup(_: &mut VulkanDevice, _: &mut WgpuDevice, _: &mut u64, shared: bool) {
    effect(5, shared as _, 0)
}
fn launch(_: &str, _: usize) {
    unreachable!()
}
fn adapter(_: &str, _: usize) {
    unreachable!()
}
struct Handle;
impl Handle {
    fn new(_: u32, _: u32) -> Self {
        Self
    }
}
enum PresentTarget {
    SharedTexture(Handle),
}
enum Command {
    ReadTexture { texture: Handle, into: u32 },
    Present { target: PresentTarget },
    Draw,
    Upload,
}
struct Frame {
    commands: Vec<Command>,
    bytes: Vec<u8>,
}
fn case(_: u64, kind: u64, _: u64) -> Frame {
    Frame {
        commands: vec![if kind == 3 {
            Command::Upload
        } else {
            Command::Draw
        }],
        bytes: vec![],
    }
}
trait Device {
    fn reference(&self) -> bool;
}
impl Device for VulkanDevice {
    fn reference(&self) -> bool {
        false
    }
}
impl Device for WgpuDevice {
    fn reference(&self) -> bool {
        true
    }
}
mod blocks {
    use super::*;
    pub fn block(d: &mut dyn Device, f: &Frame, n: u64, _: &mut u64) {
        let op = S.with_borrow_mut(|s| {
            let previous = s.events.last().unwrap()[0];
            if d.reference() {
                if matches!(f.commands.first(), Some(Command::Upload)) {
                    s.uploads += n;
                }
                if previous == 17 { 18 } else { 24 }
            } else {
                if !f.commands.is_empty() {
                    s.count += n;
                }
                if previous == 19 { 20 } else { 17 }
            }
        });
        effect(op, n, 0);
    }
    pub fn drain(d: &mut dyn Device, _: &mut u64) {
        effect(if d.reference() { 26 } else { 22 }, 0, 0)
    }
}
mod ffi {
    pub fn counter() {}
}
mod processor {
    use super::*;
    pub struct Sources;
    pub struct Held;
    impl Drop for Held {
        fn drop(&mut self) {
            effect(11, 0, 0)
        }
    }
    impl Held {
        pub fn core(&self) -> usize {
            7
        }
    }
    pub fn counters(_: fn()) {}
    pub fn complete_row(n: usize) -> String {
        format!("complete {n}")
    }
    impl Sources {
        pub fn new(_: ()) -> Self {
            Self
        }
        pub fn rows(&self, n: usize) -> [String; 0] {
            effect(6, n as _, 0);
            []
        }
        pub fn hold(&self) -> Result<Held, String> {
            let refused = seed() == 1;
            effect(8, 0, refused as _);
            if refused {
                Err("unavailable".into())
            } else {
                Ok(Held)
            }
        }
    }
    #[derive(Default)]
    pub struct Attempt;
    impl Attempt {
        pub fn say(&mut self, row: String) {
            effect(9, row.contains("heavy") as _, 0)
        }
        pub fn accepted(self) -> Vec<String> {
            effect(12, 0, 0);
            vec![]
        }
        pub fn discarded(self, _: &str) -> Vec<String> {
            effect(13, 0, 0);
            vec![]
        }
    }
}
struct Cpu<'a> {
    sources: &'a processor::Sources,
    process: usize,
    attempt: processor::Attempt,
}
fn timed(
    _: &mut Cpu,
    _: &mut [&mut dyn Device; 2],
    _: &mut u64,
    (name, _): (&str, Frame),
    core: Option<usize>,
) -> Result<(), String> {
    let set = (name == "heavy") as u64 + 2 * core.is_some() as u64;
    let failed = seed() == set + 2;
    effect(7, set, failed as _);
    if failed { Err("hot".into()) } else { Ok(()) }
}
fn sampling(_: &mut Cpu, _: &mut dyn Device, _: &mut u64, _: &Frame) {
    effect(10, 0, 0)
}
include!("attempt.in");
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for mode in ["cpu", "counts"] {
        for filter in [
            None,
            Some("draw"),
            Some("empty"),
            Some("upload"),
            Some("readback"),
            Some("shared"),
            Some("other"),
        ] {
            if mode == "cpu" && filter.is_some() {
                continue;
            }
            for seed in 0..14u64 {
                if seed == 13 && filter != Some("draw") {
                    continue;
                }
                if mode == "counts" && (2..10).contains(&seed) || mode == "cpu" && seed > 8 {
                    continue;
                }
                let process = seed % 3;
                let mut args = vec!["app".to_string(), mode.to_string(), process.to_string()];
                let mut frames = 600;
                if let Some(name) = filter {
                    args.push(name.to_string());
                    frames = if seed == 0 { 0 } else { 9 };
                    args.push(frames.to_string());
                }
                S.set(Scene {
                    args,
                    seed,
                    ..Default::default()
                });
                let code = std::panic::catch_unwind(run).err().map_or(0, |p| {
                    if let Some(c) = p.downcast_ref::<i32>() {
                        return *c;
                    }
                    if seed == 13 {
                        assert_eq!(
                            *p.downcast_ref::<&str>().unwrap(),
                            "attempt to subtract with overflow"
                        );
                        return 1;
                    }
                    assert!(
                        matches!(seed, 7 | 8 | 10..=12)
                            && p.downcast_ref::<String>().unwrap().contains("assertion")
                    );
                    1
                });
                S.with_borrow(|s| {
                    std::println!(
                        "[{},{process},{:?},{frames},{code},{:?}]",
                        (mode == "counts") as u32,
                        filter.unwrap_or(""),
                        s.events
                    )
                });
            }
        }
    }
}
