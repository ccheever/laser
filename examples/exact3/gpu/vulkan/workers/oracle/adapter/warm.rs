// The generation keeps the native objects. K requests each effect and
// chooses which displaced or partially constructed object to release.
use super::*;
use crate::{kept, presentation_mode::Warmth};
use ash::vk::Handle as _;
use worker_bridge::{gv_launch_step, gv_warming_job, gv_warming_words};

pub(crate) const RUN: usize = 16;
type State = [u32; 9];

fn step(q: &mut State, op: u32, flags: u32, result: i32) -> i32 {
    let next = gv_launch_step(q, op, flags, result).unwrap();
    assert_ne!(next, -100, "stale launch action {op}");
    next
}
fn answer(code: i32) -> ffi::Result<()> {
    vk::Result::from_raw(code).result()
}
fn legacy(cx: &ffi::Context) -> u32 {
    2 * u32::from(matches!(cx.profile.rendering, Path::Legacy))
}
fn warming_words(fragment: bool) -> Vec<u32> {
    let mut dst = vec![0; 66];
    let n = gv_warming_words(fragment.into(), &mut dst).unwrap();
    dst.truncate(n as usize);
    dst
}

// Decode the one supported descriptor, rejecting a mismatched ABI before
// any of its handles can reach the driver.
fn desc(d: &[u64; 28]) -> PipelineDesc {
    assert_eq!(&d[6..11], &[0, 0, 1, Format::Rgba8Unorm as u64, 0]);
    assert_eq!(
        &d[12..19],
        &[
            0,
            Topology::TriangleList as u64,
            0,
            1,
            Cull::None as u64,
            FrontFace::Ccw as u64,
            2
        ]
    );
    PipelineDesc {
        layout: Handle::new(d[0] as _, d[1] as _),
        shader: Handle::new(d[2] as _, d[3] as _),
        vertex_entry: ByteRange {
            offset: d[4] as _,
            length: d[5] as _,
        },
        fragment_entry: None,
        vertices: vec![],
        targets: vec![ColorTarget {
            format: Format::Rgba8Unorm,
            blend: None,
            write_mask: d[11] as _,
        }],
        depth: None,
        topology: Topology::TriangleList,
        strip_index: None,
        samples: SampleCount::One,
        cull: Cull::None,
        front: FrontFace::Ccw,
    }
}

#[derive(Default)]
pub(crate) struct Kit {
    vertex: Option<ffi::Owned<vk::ShaderModule>>,
    fragment: Option<ffi::Owned<vk::ShaderModule>>,
    layout: Option<ffi::Owned<vk::PipelineLayout>>,
    pass: Option<ffi::Owned<vk::RenderPass>>,
}
impl Kit {
    fn handles(&self) -> [u64; 4] {
        [
            self.vertex.as_ref().map_or(0, |v| v.raw.as_raw()),
            self.fragment.as_ref().map_or(0, |v| v.raw.as_raw()),
            self.layout.as_ref().map_or(0, |v| v.raw.as_raw()),
            self.pass.as_ref().map_or(0, |v| v.raw.as_raw()),
        ]
    }
    fn words(handles: [u64; 4]) -> [u64; 28] {
        let mut d = [0; 28];
        assert_eq!(gv_warming_job(&handles, &mut d).unwrap(), 28);
        d
    }
    fn create(&mut self, cx: &Rc<ffi::Context>, op: i32) -> ffi::Result<()> {
        match op {
            1 => {
                self.pass =
                    Some(legacy::PassKey::pipeline(&desc(&Self::words(self.handles()))).alone(cx)?)
            }
            2 | 3 => {
                let code = warming_words(op == 3);
                let module = cx.shader(&vk::ShaderModuleCreateInfo::default().code(&code))?;
                if op == 2 {
                    self.vertex = Some(module)
                } else {
                    self.fragment = Some(module)
                }
            }
            4 => self.layout = Some(cx.pipeline_layout(&vk::PipelineLayoutCreateInfo::default())?),
            _ => unreachable!(),
        }
        Ok(())
    }
    fn release(&mut self, q: &mut State, mut op: i32) -> i32 {
        while op == 6 {
            match q[8] {
                1 => drop(self.pass.take().unwrap()),
                2 => drop(self.vertex.take().unwrap()),
                4 => drop(self.fragment.take().unwrap()),
                8 => drop(self.layout.take().unwrap()),
                _ => unreachable!(),
            }
            op = step(q, 2, 6, 0);
        }
        op
    }
    fn build(cx: &Rc<ffi::Context>, q: &mut State, mut op: i32) -> ffi::Result<Self> {
        let mut kit = Self::default();
        while op != 5 {
            let effect = kit.create(cx, op);
            op = step(q, 2, op as _, effect.err().map_or(0, |e| e.as_raw()));
            if let Err(e) = effect {
                kit.release(q, op);
                return Err(e);
            }
        }
        Ok(kit)
    }
    #[cfg(test)]
    pub fn new(cx: &Rc<ffi::Context>) -> ffi::Result<Self> {
        let mut q = [0; 9];
        let op = step(&mut q, 1, legacy(cx), 0);
        Self::build(cx, &mut q, op)
    }
    pub(super) fn job(&self) -> Prepared {
        Self::decode(self.handles())
    }
    fn decode(handles: [u64; 4]) -> Prepared {
        let d = Self::words(handles);
        let stage = |i: usize| {
            let bytes = d[i + 2].to_le_bytes();
            (
                vk::ShaderStageFlags::from_raw(d[i] as _),
                vk::ShaderModule::from_raw(d[i + 1]),
                std::ffi::CStr::from_bytes_until_nul(&bytes)
                    .unwrap()
                    .to_owned(),
            )
        };
        Prepared {
            desc: desc(&d),
            stages: vec![stage(19), stage(22)],
            layout: vk::PipelineLayout::from_raw(d[25]),
            pass: (d[26] != 0).then(|| vk::RenderPass::from_raw(d[26])),
            feedback: d[27] != 0,
            #[cfg(test)]
            matched: Default::default(),
            #[cfg(all(test, feature = "corpus"))]
            fresh: vec![],
        }
    }
    pub fn task(&self, compiler: &Arc<ffi::Compiler>) -> kept::Task {
        let ticket = compiler.with_session(|rows| rows.schedule(0, &self.handles()).unwrap());
        assert_ne!(ticket, 0, "cannot reserve warming job");
        let queued = Queued {
            ticket: Some(ticket),
            compiler: compiler.clone(),
        };
        Box::new(move || queued.run())
    }
}

// A refused start drops the closure without running it. In that case
// remove the original reservation while the device is still retained.
struct Queued {
    ticket: Option<u64>,
    compiler: Arc<ffi::Compiler>,
}
impl Queued {
    fn run(mut self) {
        let ticket = self.ticket.take().unwrap();
        let mut handles = [0; 4];
        assert!(
            self.compiler
                .with_session(|rows| rows.dispatch(0, ticket, 1, &mut handles).unwrap())
        );
        Kit::decode(handles).warm(&self.compiler);
    }
}
impl Drop for Queued {
    fn drop(&mut self) {
        if let Some(ticket) = self.ticket.take() {
            assert!(
                self.compiler
                    .with_session(|rows| rows.dispatch(0, ticket, 0, &mut []).unwrap())
            );
        }
    }
}
impl Prepared {
    pub(super) fn warm(&self, compiler: &Arc<ffi::Compiler>) {
        drop(self.with_record(|info, _| compiler.warm(info)).0)
    }
}

pub(crate) struct Launch<W: Warmth> {
    pub kept: kept::Kept<W>,
    pub kit: Option<Kit>,
    q: State,
}
impl<W: Warmth> Launch<W> {
    pub fn open(cx: &Rc<ffi::Context>) -> ffi::Result<Self> {
        let mut this = Self {
            kept: Default::default(),
            kit: None,
            q: [0; 9],
        };
        let flags = legacy(cx);
        #[cfg(test)]
        let flags = flags | u32::from(crate::model::cold());
        let op = step(&mut this.q, 0, flags, 0);
        if op != 0 {
            this.prepare(cx, op)?;
        }
        Ok(this)
    }
    pub fn warm(&mut self, cx: &Rc<ffi::Context>) -> ffi::Result<()> {
        let op = step(&mut self.q, 1, legacy(cx), 0);
        self.prepare(cx, op)
    }
    fn prepare(&mut self, cx: &Rc<ffi::Context>, op: i32) -> ffi::Result<()> {
        if let Ok(kit) = Kit::build(cx, &mut self.q, op) {
            kit.job().warm(&cx.compiler());
            let next = step(&mut self.q, 2, 5, 0);
            if let Some(mut old) = self.kit.replace(kit) {
                old.release(&mut self.q, next);
            }
        }
        answer(step(&mut self.q, 10, cx.warming_lost().into(), 0))
    }
    pub fn end(&mut self, until: std::time::Instant) -> ffi::Result<()> {
        assert_eq!(step(&mut self.q, 6, 0, 0), 10);
        let done = self.kept.end_by(Some(until)).map_or(-1, i32::from);
        answer(step(&mut self.q, 7, 0, done))
    }
    pub fn abandon(&mut self) -> (kept::Kept<W>, Option<Kit>) {
        assert_eq!(step(&mut self.q, 8, 0, 0), 11);
        (std::mem::take(&mut self.kept), self.kit.take())
    }
    fn grow(&mut self, cx: &Rc<ffi::Context>, op: i32) {
        if matches!(op, 7 | 8) {
            let compiler = cx.compiler();
            self.kept.grow(
                kept::MOST,
                || (op == 8).then(|| self.kit.as_ref().unwrap().task(&compiler)),
                || cx.spawn_fault(),
            );
        }
    }
    pub fn registered(
        &mut self,
        cx: &Rc<ffi::Context>,
        entries: impl IntoIterator<Item = usize>,
        loaded: bool,
    ) {
        if step(&mut self.q, 11, 0, 0) == 0 {
            return;
        }
        for n in entries {
            let register = |q: &mut State, wrap| {
                worker_bridge::gv_launch_register(q, loaded.into(), n as _, usize::MAX as _, wrap)
                    .unwrap()
            };
            let mut op = register(&mut self.q, 0);
            if op == -101 {
                // Only K detects overflow. Raise the native addition panic
                // under overflow-checks. Only a wrapping build can resume.
                let _ = std::hint::black_box(usize::MAX) + 1;
                op = register(&mut self.q, 1);
            }
            assert!(op >= 0);
            if op != 0 {
                self.grow(cx, op);
                assert_eq!(step(&mut self.q, 5, 0, 0), 9);
                self.kept.whole();
                break;
            }
        }
    }
    pub fn keep(&mut self, cx: &Rc<ffi::Context>, loaded: bool) {
        let op = step(&mut self.q, 4, loaded.into(), 0);
        self.grow(cx, op)
    }
}
impl<W: Warmth> Drop for Launch<W> {
    fn drop(&mut self) {
        if let Some(mut kit) = self.kit.take() {
            assert_eq!(step(&mut self.q, 6, 0, 0), 10);
            drop(std::mem::take(&mut self.kept));
            assert_eq!(step(&mut self.q, 7, 0, 1), 0);
            let op = step(&mut self.q, 9, 0, 0);
            kit.release(&mut self.q, op);
        }
    }
}
