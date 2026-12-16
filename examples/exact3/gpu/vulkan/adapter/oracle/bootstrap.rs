// Record the order and arguments of Context::on_adapter host calls.
// Drop records failed construction while its partially built state is live.
#![allow(dead_code)]
use ash::vk::{self, Handle};
use std::{cell::RefCell, io::Write, rc::Rc, sync::Arc};
type Fields = Vec<(usize, u64)>;
struct Event(u32, Fields, u32, i32, u64);
#[derive(Default)]
struct Recorder {
    events: Vec<Event>,
    fail: u32,
    refused: bool,
    pools: u32,
}
thread_local! {static REC:RefCell<Recorder>=RefCell::default();}
fn emit(op: u32, args: Fields) {
    REC.with_borrow_mut(|r| r.events.push(Event(op, args, 0, 0, 0)))
}
fn make(op: u32, args: Fields) -> Result<u64, &'static str> {
    REC.with_borrow_mut(|r| {
        let bad = op == r.fail;
        let value = if bad { 0 } else { (u64::from(op) << 48) + 7 };
        let code = if bad {
            -2
        } else if op == 15 && r.refused {
            -3
        } else {
            0
        };
        r.events.push(Event(op, args, bad as u32, code, value));
        if bad {
            Err("fixture failure")
        } else {
            Ok(value)
        }
    })
}
struct Instance {
    platform: Option<u64>,
    raw: u64,
}
struct Adapter {
    physical: u64,
    profile: u64,
    properties: (),
    max_buffer_size: u64,
    family: u32,
}
impl Adapter {
    fn create<M>(
        &self,
        instance: &Instance,
        requested: u64,
        _: Option<&()>,
    ) -> Result<(u64, u64), String> {
        let device = make(
            11,
            vec![(2, instance.raw), (3, self.physical), (5, requested)],
        )?;
        Ok((device, 5))
    }
}
struct Extensions;
impl Extensions {
    fn load(profile: u64, instance: &u64, device: &u64) -> Self {
        emit(12, vec![(2, *instance), (4, profile), (7, *device)]);
        Self
    }
}
mod swapchain {
    use super::*;
    pub struct Wsi;
    impl Wsi {
        pub fn new(instance: &Instance, device: &u64, a: &Adapter) -> Self {
            emit(
                13,
                vec![
                    (1, instance.platform.unwrap()),
                    (7, *device),
                    (3, a.physical),
                ],
            );
            Self
        }
    }
}
struct SharedPool;
impl SharedPool {
    fn new(pool: vk::CommandPool) -> Self {
        assert!(pool.is_null());
        Self
    }
}
struct Compiler;
impl Compiler {
    fn new(device: u64, cache: vk::PipelineCache) -> Self {
        emit(
            if cache.is_null() { 14 } else { 16 },
            vec![(7, device), (8, cache.as_raw())],
        );
        Self
    }
}
struct AllocationSizes(u64, u64);
impl AllocationSizes {
    fn new(device: u64, host: u64) -> Self {
        Self(device, host)
    }
}
struct AllocatorCreateDesc {
    instance: u64,
    device: u64,
    physical_device: u64,
    debug_settings: (),
    buffer_device_address: bool,
    allocation_sizes: AllocationSizes,
}
struct Allocator(u64);
impl Allocator {
    fn new(d: &AllocatorCreateDesc) -> Result<Self, &'static str> {
        let index = REC.with_borrow_mut(|r| {
            r.pools += 1;
            r.pools
        });
        make(
            16 + index,
            vec![
                (2, d.instance),
                (3, d.physical_device),
                (7, d.device),
                (10, d.allocation_sizes.0),
                (11, d.allocation_sizes.1),
                (12, d.buffer_device_address as u64),
            ],
        )
        .map(Self)
    }
}
impl Drop for Allocator {
    fn drop(&mut self) {
        emit(19, vec![(13, self.0)])
    }
}
struct MemoryPools {
    device: Allocator,
    staging: Allocator,
}
struct Context {
    wsi: Option<swapchain::Wsi>,
    instance: Rc<Instance>,
    queue: u64,
    extensions: Extensions,
    idle_wait: (),
    native_loss: (),
    physical: u64,
    profile: u64,
    properties: (),
    max_buffer_size: u64,
    trace: (),
    laps: (),
    compiler: Arc<Compiler>,
    raw: u64,
    family: u32,
    commands: RefCell<SharedPool>,
    cache: vk::PipelineCache,
    semaphore: vk::Semaphore,
    fences: [vk::Fence; 3],
    memory: RefCell<Option<MemoryPools>>,
}
impl Drop for Context {
    fn drop(&mut self) {
        emit(
            20,
            vec![(7, self.raw), (8, self.cache.as_raw()), (13, 0), (15, 0)],
        )
    }
}
impl Context {
    fn prepare<M>(&mut self, cache: &[u8]) -> Result<Option<vk::Result>, vk::Result> {
        let cache = make(15, vec![(6, cache.len() as u64), (7, self.raw)])
            .map_err(|_| vk::Result::ERROR_OUT_OF_DEVICE_MEMORY)?;
        self.cache = vk::PipelineCache::from_raw(cache);
        Ok(REC.with_borrow(|r| r.refused.then_some(vk::Result::ERROR_INITIALIZATION_FAILED)))
    }
    fn open<M>(
        instance: Rc<Instance>,
        a: Adapter,
        requested: u64,
        cache: &[u8],
        provider: Option<&()>,
    ) -> Result<(Rc<Self>, Option<vk::Result>), String> {
        include!("gv_bootstrap.inc")
    }
}
fn run(f: &mut std::fs::File, q: &mut [u64], events: Vec<Event>) {
    writeln!(
        f,
        "start {}",
        q.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
    )
    .unwrap();
    let (mut status, mut code, mut value) = (0, 0, 0);
    for Event(op, args, bad, e, v) in events {
        q[17] = value;
        let next = runtime_bridge::gv_bootstrap_next(q, status, code).unwrap();
        assert_eq!(next, op, "request mismatch {q:?}");
        assert_eq!(q[0], op as u64);
        for &(k, expected) in &args {
            assert_eq!(q[k], expected, "word {k} at {op}")
        }
        writeln!(
            f,
            "step {status}|{code}|{op}|{}|{value}.",
            args.iter()
                .map(|(i, v)| format!("{i}={v}"))
                .collect::<Vec<_>>()
                .join(",")
        )
        .unwrap();
        (status, code, value) = (bad, e, v);
    }
}
fn take() -> Vec<Event> {
    REC.with_borrow_mut(|r| std::mem::take(&mut r.events))
}
#[test]
fn initialize() {
    let mut file = std::fs::File::create(std::env::var_os("GV_FLOW").unwrap()).unwrap();
    for platform in 0..=4 {
        for cache in [&[][..], &b"abcdefg"[..]] {
            for refused in [false, true] {
                if refused && cache.is_empty() {
                    continue;
                }
                for fail in [0, 11, 15, 17, 18] {
                    let instance = Rc::new(Instance {
                        platform: (platform != 0).then_some(platform),
                        raw: 0x123456789abc,
                    });
                    let a = Adapter {
                        physical: 0x234567abcdef,
                        profile: 0x45,
                        properties: (),
                        max_buffer_size: 1000,
                        family: 7,
                    };
                    let requested = 0x5130000000;
                    let mut q = vec![
                        1,
                        platform,
                        instance.raw,
                        a.physical,
                        a.profile,
                        requested,
                        cache.len() as u64,
                    ];
                    q.resize(18, 99);
                    REC.set(Recorder {
                        fail,
                        refused,
                        ..Default::default()
                    });
                    let result = Context::open::<()>(instance, a, requested, cache, None);
                    match &result {
                        Ok((cx, answer)) => {
                            let memory = cx.memory.borrow();
                            let pools = memory.as_ref().unwrap();
                            let code = answer.map_or(0, |e| e.as_raw() as u32 as u64);
                            emit(
                                90,
                                vec![
                                    (7, cx.raw),
                                    (8, cx.cache.as_raw()),
                                    (9, code),
                                    (13, pools.device.0),
                                    (14, pools.staging.0),
                                    (15, 1),
                                    (16, 0),
                                ],
                            );
                        }
                        Err(e) => {
                            let op = if e == "fixture failure" {
                                91
                            } else if e.starts_with("initialize Vulkan queue:") {
                                92
                            } else if e.starts_with("initialize Vulkan memory:") {
                                93
                            } else {
                                panic!("{e}")
                            };
                            emit(op, vec![(7, 0), (8, 0), (9, 0), (13, 0), (14, 0), (15, 0)]);
                        }
                    }
                    run(&mut file, &mut q, take());
                    drop(result);
                }
            }
        }
    }
}
