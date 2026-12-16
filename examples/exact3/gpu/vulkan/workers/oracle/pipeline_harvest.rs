#![allow(dead_code, unused_unsafe)]
// Only the host device is scripted. The original Compiler, Made, Calls,
// and all Context methods are compiled directly from the pinned file.
use ::ash::vk::{self, Handle as _};
use std::{
    cell::{Cell, RefCell},
    io::Write,
    rc::Rc,
    sync::Arc,
};
use worker_bridge::gv_pipeline_step as step;
type Result<T> = std::result::Result<T, vk::Result>;
thread_local! {
    static OVERLAP: Cell<Option<Arc<std::sync::Barrier>>> = const { Cell::new(None) };
    static SCRIPT: Cell<(i32,usize)> = const { Cell::new((0,0)) };
    static READ: Cell<(usize,i32,usize,i32)> = const { Cell::new((0,0,0,0)) };
    static LOG: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}
fn mark(op: u32) {
    LOG.with_borrow_mut(|v| v.push(op))
}
fn read(
    _: vk::Device,
    _: vk::PipelineCache,
    size: &mut usize,
    out: *mut std::ffi::c_void,
) -> vk::Result {
    let (n, first, m, second) = READ.get();
    if out.is_null() {
        mark(6);
        *size = n;
        vk::Result::from_raw(first)
    } else {
        mark(7);
        assert_eq!(*size, n);
        assert!(m <= n);
        // The reference called with a live Vec of capacity n. A zero-size
        // read leaves its aligned dangling pointer untouched.
        if m != 0 {
            unsafe { std::ptr::write_bytes(out.cast::<u8>(), 0xa7, m) }
        }
        *size = m;
        vk::Result::from_raw(second)
    }
}
mod ash {
    use super::*;
    #[derive(Clone)]
    pub struct Device;
    pub struct Table {
        pub get_pipeline_cache_data:
            fn(vk::Device, vk::PipelineCache, &mut usize, *mut std::ffi::c_void) -> vk::Result,
    }
    impl Device {
        pub fn handle(&self) -> vk::Device {
            vk::Device::from_raw(1)
        }
        pub fn fp_v1_0(&self) -> Table {
            Table {
                get_pipeline_cache_data: read,
            }
        }
        pub fn create_graphics_pipelines(
            &self,
            cache: vk::PipelineCache,
            info: &[vk::GraphicsPipelineCreateInfo<'_>],
            _: Option<()>,
        ) -> std::result::Result<Vec<vk::Pipeline>, (Vec<vk::Pipeline>, vk::Result)> {
            assert_eq!(info.len(), 1);
            if let Some(b) = OVERLAP.take() {
                b.wait();
            }
            mark(if cache.is_null() { 2 } else { 1 });
            let (code, n) = SCRIPT.get();
            if code == 0 {
                Ok(vec![vk::Pipeline::from_raw(99)])
            } else {
                Err((
                    (1..=n).map(|v| vk::Pipeline::from_raw(v as u64)).collect(),
                    vk::Result::from_raw(code),
                ))
            }
        }
        pub fn destroy_pipeline(&self, raw: vk::Pipeline, _: Option<()>) {
            assert_ne!(raw.as_raw(), 99);
            mark(3)
        }
    }
}
trait Release {
    fn destroy(self, device: &ash::Device);
}
impl Release for vk::Pipeline {
    fn destroy(self, _: &ash::Device) {
        assert_eq!(self.as_raw(), 99);
        mark(4)
    }
}
struct Owned<T>(T);
impl Owned<vk::Pipeline> {
    fn new(raw: vk::Pipeline, _: &Rc<Context>) -> Self {
        assert_eq!(raw.as_raw(), 99);
        mark(5);
        Self(raw)
    }
}
struct Trace {
    no_cache: bool,
}
impl Trace {
    fn pipeline(&mut self) -> Option<pipelines::Dealt> {
        None
    }
    fn spawn(&mut self) -> bool {
        false
    }
}
mod trace {
    pub fn injected() {}
}
enum Point {
    Pipeline,
}
struct Context {
    raw: ash::Device,
    compiler: Arc<pipelines::Compiler>,
    cache: vk::PipelineCache,
    trace: RefCell<Trace>,
}
impl Context {
    fn inject(&self, _: Point) -> Result<()> {
        Ok(())
    }
    fn new() -> Rc<Self> {
        let cache = vk::PipelineCache::from_raw(7);
        Rc::new(Self {
            cache,
            raw: ash::Device,
            compiler: Arc::new(pipelines::Compiler::new(ash::Device, cache)),
            trace: RefCell::new(Trace { no_cache: false }),
        })
    }
}
#[path = "../src/ffi/pipelines.rs"]
mod pipelines;
#[test]
fn pipeline_capture() {
    let mut out = std::io::BufWriter::new(
        std::fs::File::create(std::env::var_os("GV_PIPELINE").unwrap()).unwrap(),
    );
    let cx = Context::new();
    let mut totals = [0; 4];
    for flags in [0, 2, 1, 3, 5, 7] {
        // Observe the first loss independently on real and dealt paths.
        let cx = Context::new();
        let mut totals = [0; 4];
        let mut nth = 0u64;
        let warm = flags & 1 != 0;
        let dealt = flags & 4 != 0;
        cx.trace.borrow_mut().no_cache = flags & 2 != 0;
        for code in [0, -1, 2, -4, -5] {
            if dealt && code == 0 {
                continue;
            }
            for n in [0, 1, 3] {
                for own in [false, true] {
                    if own && (warm || code != 0) || code == 0 && n > 0 {
                        continue;
                    }
                    SCRIPT.set((code, n));
                    if warm {
                        nth += 1
                    }
                    if dealt {
                        cx.deal_warming(nth, vk::Result::from_raw(code))
                    }
                    let compiler = cx.compiler();
                    let made = if warm {
                        compiler.warm(Default::default())
                    } else {
                        compiler.create(Default::default())
                    };
                    let answer = made.as_ref().err().map_or(0, |e| e.as_raw());
                    let live = compiler.reference_counts();
                    if own {
                        let _owned = cx.own_pipeline(made.unwrap());
                        cx.released_pipeline();
                    } else {
                        drop(made)
                    }
                    let after = compiler.reference_counts();
                    let log = LOG.take();
                    let mut q = [0; 6];
                    let mut observed = vec![];
                    let mut act = step(&mut q, &mut totals, 0, code, flags).unwrap();
                    if act == 1 || act == 2 {
                        observed.push(act);
                        act = step(&mut q, &mut totals, 1, code, n as u64).unwrap();
                    }
                    while act == 3 {
                        observed.push(act);
                        assert!(observed.len() < 6);
                        act = step(&mut q, &mut totals, 2, 0, 0).unwrap();
                    }
                    assert_eq!(answer, q[2] as i32);
                    assert_eq!(live, totals);
                    if act == 10 {
                        let release =
                            step(&mut q, &mut totals, if own { 4 } else { 3 }, 0, 0).unwrap();
                        observed.push(release);
                        act = step(&mut q, &mut totals, 5, 0, 0).unwrap();
                    }
                    assert_eq!(act, 0);
                    assert_eq!(observed, log);
                    assert_eq!(after, totals);
                    assert_eq!(cx.warming_lost(), totals[0] != 0);
                    let list = if log.is_empty() {
                        "-".into()
                    } else {
                        log.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
                    };
                    writeln!(
                        out,
                        "call {flags} {code} {n} {} {answer} {} {} {} {} {} {} {list}",
                        own as u8, live[0], live[1], live[2], live[3], after[2], after[3]
                    )
                    .unwrap();
                }
            }
        }
    }
    for (n, first, m, second) in [
        (0, 0, 0, 0),
        (1, 0, 1, 0),
        (4, 0, 3, 0),
        (4, 0, 4, 0),
        (4, 0, 0, 5),
        (6, 0, 0, -4),
        (9, -1, 0, 0),
        (7, 5, 0, 0),
        (usize::MAX, 0, 0, 0),
    ] {
        for limit in [0, 1, 3, 4, 5, 6, 7, 9, 64 << 20] {
            READ.set((n, first, m, second));
            let actual = cx.cache_data(limit);
            let (answer, size, code) = match actual {
                Ok(Ok(bytes)) => {
                    assert!(bytes.iter().all(|&b| b == 0xa7));
                    (9, bytes.len(), 0)
                }
                Ok(Err(size)) => (8, size, 0),
                Err(e) => (0, 0, e.as_raw()),
            };
            let log = LOG.take();
            let mut q = [0; 6];
            assert_eq!(step(&mut q, &mut totals, 6, 0, limit as u64).unwrap(), 6);
            let mut op = step(&mut q, &mut totals, 7, first, n as u64).unwrap();
            if op == 7 {
                assert_eq!(log, [6, 7]);
                assert_eq!(q[4], n as u64);
                op = step(&mut q, &mut totals, 8, second, m as u64).unwrap();
            } else {
                assert_eq!(log, [6])
            }
            assert_eq!(op, answer);
            assert_eq!(q[2] as i32, code);
            if answer != 0 {
                assert_eq!(q[4] as usize, size)
            }
            writeln!(
                out,
                "cache {limit} {n} {first} {m} {second} {answer} {size} {code} {}",
                log.len()
            )
            .unwrap();
        }
    }
}
