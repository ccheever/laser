// Instrument the unmodified Launch, Kit and Prepared methods. This module
// supplies synchronous effect recorders in place of a Vulkan host.
use exact_gpu_device::*;
use std::{
    cell::{Cell, RefCell},
    ffi::CString,
    rc::Rc,
    sync::Arc,
};
use worker_bridge::{gv_launch_step as step, gv_warming_words as words};
thread_local! {
    static LOG: RefCell<Vec<i32>> = const { RefCell::new(Vec::new()) };
    static FAULT: Cell<(i32,i32)> = const { Cell::new((0,0)) };
    static LOST: Cell<bool> = const { Cell::new(false) };
    static COLD: Cell<bool> = const { Cell::new(false) };
    static END: Cell<i32> = const { Cell::new(0) };
}
fn mark(action: i32) {
    LOG.with_borrow_mut(|v| v.push(action));
}
fn take() -> Vec<i32> {
    LOG.take()
}
fn requested(action: i32) -> ffi::Result<()> {
    mark(action);
    let (op, code) = FAULT.get();
    if op == action {
        Err(vk::Result::from_raw(code))
    } else {
        Ok(())
    }
}
fn result<T>(value: ffi::Result<T>) -> i32 {
    value.err().map_or(0, |e| e.as_raw())
}
mod model {
    pub fn cold() -> bool {
        super::COLD.get()
    }
}
mod presentation_mode {
    pub trait Warmth {}
    impl Warmth for () {}
}
mod kept {
    use super::*;
    pub const MOST: usize = 7;
    pub type Task = Box<dyn FnOnce() + Send>;
    pub struct Kept<W>(std::marker::PhantomData<W>);
    impl<W> Default for Kept<W> {
        fn default() -> Self {
            Self(std::marker::PhantomData)
        }
    }
    impl<W> Kept<W> {
        pub fn grow(
            &mut self,
            n: usize,
            w: impl Fn() -> Option<Task>,
            _: impl Fn() -> std::io::Result<()>,
        ) {
            assert_eq!(n, 7);
            if let Some(task) = w() {
                mark(8);
                task()
            } else {
                mark(7)
            }
        }
        pub fn whole(&self) {
            mark(9)
        }
        pub fn end_by(&mut self, deadline: Option<std::time::Instant>) -> Result<bool, ()> {
            assert!(deadline.is_some());
            mark(10);
            match END.get() {
                -1 => Err(()),
                0 => Ok(false),
                _ => Ok(true),
            }
        }
    }
}
enum Path {
    Legacy,
    Dynamic,
}
mod legacy {
    use super::*;
    pub struct PassKey;
    impl PassKey {
        pub fn pipeline(_: &PipelineDesc) -> Self {
            Self
        }
        pub fn alone(self, _: &Rc<ffi::Context>) -> ffi::Result<ffi::Owned<vk::RenderPass>> {
            ffi::own(1)
        }
    }
}
struct Profile {
    rendering: Path,
}
mod ffi {
    use super::*;
    pub type Result<T> = std::result::Result<T, vk::Result>;
    pub struct Owned<T> {
        pub raw: T,
        id: i32,
    }
    impl<T> Drop for Owned<T> {
        fn drop(&mut self) {
            mark(-self.id)
        }
    }
    pub fn own<T: vk::Handle>(id: i32) -> Result<Owned<T>> {
        requested(id)?;
        Ok(Owned {
            raw: T::from_raw(id as u64),
            id,
        })
    }
    pub struct Context {
        pub profile: Profile,
    }
    // This host runs warm tasks synchronously on the calling thread.
    // The production Compiler supplies the same accessor under its mutex.
    pub struct Compiler;
    impl Compiler {
        pub fn with_session<T>(&self, f: impl FnOnce(&mut worker_bridge::compiler::host::Session) -> T) -> T {
            thread_local! {
                static ROWS: RefCell<worker_bridge::compiler::host::Session> = {
                    let mut s=worker_bridge::compiler::host::Session::new(1).unwrap();
                    s.create(0).unwrap();
                    RefCell::new(s)
                };
            }
            ROWS.with_borrow_mut(f)
        }
    }
    impl Context {
        pub fn compiler(&self) -> Arc<Compiler> {
            Arc::new(Compiler)
        }
        pub fn warming_lost(&self) -> bool {
            LOST.get()
        }
        pub fn spawn_fault(&self) -> std::io::Result<()> {
            Ok(())
        }
        pub fn shader(
            &self,
            info: &vk::ShaderModuleCreateInfo<'_>,
        ) -> Result<Owned<vk::ShaderModule>> {
            // The live module passes a borrowed Vec<u32> for this call.
            let actual = unsafe { std::slice::from_raw_parts(info.p_code, info.code_size / 4) };
            let fragment = actual[11] == 4;
            let mut dst = [0xa5a5a5a5; 67];
            let n = words(fragment.into(), &mut dst).unwrap() as usize;
            assert_eq!(actual, &dst[..n]);
            assert_eq!(dst[n], 0xa5a5a5a5);
            own(if fragment { 3 } else { 2 })
        }
        pub fn pipeline_layout(
            &self,
            info: &vk::PipelineLayoutCreateInfo<'_>,
        ) -> Result<Owned<vk::PipelineLayout>> {
            assert_eq!(info.set_layout_count, 0);
            own(4)
        }
    }
    impl Compiler {
        pub fn warm(&self, _: vk::GraphicsPipelineCreateInfo<'_>) -> Result<u32> {
            let r = requested(5);
            if r == Err(vk::Result::ERROR_DEVICE_LOST) {
                LOST.set(true)
            }
            r.map(|_| 1)
        }
    }
}
struct Prepared {
    desc: PipelineDesc,
    stages: Vec<(vk::ShaderStageFlags, vk::ShaderModule, CString)>,
    layout: vk::PipelineLayout,
    pass: Option<vk::RenderPass>,
    feedback: bool,
    matched: (),
}
impl Prepared {
    fn with_record<T>(
        &self,
        f: impl FnOnce(vk::GraphicsPipelineCreateInfo<'_>, &[vk::Format]) -> T,
    ) -> (T, ()) {
        use vk::Handle as _;
        assert_eq!(self.desc.targets.len(), 1);
        assert_eq!(self.desc.targets[0].write_mask, 15);
        assert_eq!(self.desc.targets[0].format, Format::Rgba8Unorm);
        assert_eq!(self.layout.as_raw(), 4);
        assert_eq!(self.stages.len(), 2);
        for (i, (stage, module, name)) in self.stages.iter().enumerate() {
            assert_eq!(stage.as_raw(), [1, 16][i]);
            assert_eq!(module.as_raw(), 2 + i as u64);
            assert_eq!(name.as_bytes(), b"main");
        }
        assert!(!self.feedback);
        if matches!(std::env::var("GV_ENTRY").as_deref(), Ok("schedule" | "dispatch")) {
            mark(100 + self.pass.map_or(0, |p| p.as_raw() as i32));
        }
        (f(Default::default(), &[]), ())
    }
}
#[path = "../src/resources/warm.rs"]
mod warm;
fn context(legacy: bool) -> Rc<ffi::Context> {
    Rc::new(ffi::Context {
        profile: Profile {
            rendering: if legacy { Path::Legacy } else { Path::Dynamic },
        },
    })
}
fn drive(q: &mut [u32; 9], mut act: i32, fault: i32, code: i32) -> (Vec<i32>, i32) {
    let mut effects = vec![];
    while act > 0 {
        assert!((1..=6).contains(&act) && effects.len() < 12);
        effects.push(if act == 6 {
            -(q[8].trailing_zeros() as i32) - 1
        } else {
            act
        });
        act = step(q, 2, act as u32, if act == fault { code } else { 0 }).unwrap();
    }
    (effects, act)
}
#[test]
fn launch_capture() {
    let mut out = std::io::BufWriter::new(
        std::fs::File::create(std::env::var_os("GV_LAUNCH").unwrap()).unwrap(),
    );
    let list = |v: &[i32]| {
        if v.is_empty() {
            "-".into()
        } else {
            v.iter().map(i32::to_string).collect::<Vec<_>>().join(",")
        }
    };
    for legacy in [false, true] {
        use vk::Handle as _;
        let kit = warm::Kit::new(&context(legacy)).unwrap();
        let job = kit.job();
        let d = job.desc;
        let target = &d.targets[0];
        let sample = match d.samples {
            SampleCount::One => 1,
            SampleCount::Two => 2,
            SampleCount::Four => 4,
        };
        let name = |value: &CString| {
            let mut full = [0u8; 8];
            let bytes = value.as_bytes_with_nul();
            full[..bytes.len()].copy_from_slice(bytes);
            u64::from_le_bytes(full)
        };
        let expected = [
            d.layout.index as u64,
            d.layout.generation as u64,
            d.shader.index as u64,
            d.shader.generation as u64,
            d.vertex_entry.offset as u64,
            d.vertex_entry.length as u64,
            d.fragment_entry.is_some() as u64,
            d.vertices.len() as u64,
            d.targets.len() as u64,
            target.format.clone() as u64,
            target.blend.is_some() as u64,
            target.write_mask as u64,
            d.depth.is_some() as u64,
            d.topology as u64,
            d.strip_index.is_some() as u64,
            sample,
            d.cull as u64,
            d.front as u64,
            job.stages.len() as u64,
            job.stages[0].0.as_raw() as u64,
            job.stages[0].1.as_raw(),
            name(&job.stages[0].2),
            job.stages[1].0.as_raw() as u64,
            job.stages[1].1.as_raw(),
            name(&job.stages[1].2),
            job.layout.as_raw(),
            job.pass.map_or(0, |p| p.as_raw()),
            job.feedback as u64,
        ];
        let mut actual = [!0u64; 28];
        assert_eq!(
            worker_bridge::gv_warming_job(&[2, 3, 4, legacy as u64], &mut actual).unwrap(),
            28
        );
        assert_eq!(actual, expected);
        writeln!(
            out,
            "job {} {}",
            legacy as u8,
            expected
                .iter()
                .map(u64::to_string)
                .collect::<Vec<_>>()
                .join(",")
        )
        .unwrap();
    }
    for frag in 0..=1 {
        let actual = warm::reference_words(frag != 0);
        writeln!(
            out,
            "words {frag} {}",
            actual
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(",")
        )
        .unwrap();
    }
    for legacy in [false, true] {
        for cold in [false, true] {
            let flags = cold as u32 + 2 * legacy as u32;
            let cx = context(legacy);
            for fault in 0..=5 {
                for code in [-1, -4] {
                    take();
                    FAULT.set((fault, code));
                    LOST.set(false);
                    COLD.set(cold);
                    let mut q = [0; 9];
                    let launch = warm::Launch::<()>::open(&cx);
                    let start = step(&mut q, 0, flags, 0).unwrap();
                    let (mut log, answer) = drive(&mut q, start, fault, code);
                    if launch.is_err() && q[2] != 0 {
                        assert_eq!(step(&mut q, 6, 0, 0).unwrap(), 10);
                        assert_eq!(step(&mut q, 7, 0, 1).unwrap(), 0);
                        let op = step(&mut q, 9, 0, 0).unwrap();
                        log.extend(drive(&mut q, op, 0, 0).0);
                    }
                    let actual = take();
                    assert_eq!(log, actual, "open {flags} {fault} {code}");
                    assert_eq!(answer, launch.as_ref().err().map_or(0, |e| e.as_raw()));
                    writeln!(
                        out,
                        "open {flags} {fault} {code} {answer} {}",
                        list(&actual)
                    )
                    .unwrap();
                }
            }
            for kit in [false, true] {
                for loaded in [false, true] {
                    take();
                    LOST.set(false);
                    COLD.set(cold);
                    let fault = if kit { 0 } else { 2 };
                    FAULT.set((fault, -1));
                    let mut launch = warm::Launch::<()>::open(&cx).unwrap();
                    let mut q = [0; 9];
                    let op = step(&mut q, 0, flags, 0).unwrap();
                    drive(&mut q, op, fault, -1);
                    take();
                    for entries in [0, 1, 8, 6, 4, 16] {
                        launch.registered(&cx, [entries], loaded);
                        let mut log = vec![];
                        let op = step(&mut q, 3, loaded as u32, entries as i32).unwrap();
                        if op == 7 || op == 8 {
                            log.push(op);
                            if op == 8 {
                                log.push(5)
                            }
                        }
                        if q[3] == 9 {
                            log.push(step(&mut q, 5, 0, 0).unwrap())
                        }
                        let actual = take();
                        assert_eq!(log, actual);
                        writeln!(
                            out,
                            "register {flags} {fault} {} {entries} {}",
                            loaded as u32,
                            list(&actual)
                        )
                        .unwrap();
                    }
                    for end in [-1, 0, 1, 1] {
                        END.set(end);
                        let answer = result(launch.end(std::time::Instant::now()));
                        assert_eq!(step(&mut q, 6, 0, 0).unwrap(), 10);
                        assert_eq!(step(&mut q, 7, 0, end).unwrap(), answer);
                        assert_eq!(take(), [10]);
                        writeln!(out, "end {end} {answer}").unwrap();
                    }
                    let op = step(&mut q, 9, 0, 0).unwrap();
                    let log = drive(&mut q, op, 0, 0).0;
                    drop(launch);
                    assert_eq!(log, take());
                }
            }
        }
    }
    // The failed construction has no pipeline call. Only a loss reported
    // by the compiler should still be visible on a later successful build.
    for at in [2, 5] {
        let cx = context(false);
        COLD.set(true);
        LOST.set(false);
        let mut launch = warm::Launch::<()>::open(&cx).unwrap();
        FAULT.set((at, -4));
        let first = result(launch.warm(&cx));
        FAULT.set((0, 0));
        let retry = result(launch.warm(&cx));
        writeln!(out, "retry {at} {first} {retry}").unwrap();
    }
}
