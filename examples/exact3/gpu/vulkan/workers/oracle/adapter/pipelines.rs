use super::*;
use ::ash::vk::Handle as _;
use std::sync::Mutex;
use worker_bridge::{compiler::host::Session, gv_pipeline_step};

// SAFETY: this specific generated owner has Route=(), numeric fields,
// and exclusively owned native heap allocations. No pointer escapes a
// method. The mutex serializes all access, including on another thread.
struct Rows(Session);
unsafe impl Send for Rows {}

type Job = [u64; 6];
struct State {
    rows: Rows,
    totals: [u64; 4],
    #[cfg(test)]
    threads: Vec<std::thread::ThreadId>,
}
impl State {
    fn step(&mut self, q: &mut Job, event: u32, code: i32, n: u64) -> u32 {
        let op = gv_pipeline_step(q, &mut self.totals, event, code, n).unwrap();
        assert_ne!(op, 11, "invalid pipeline event {event}");
        op
    }
}
pub(crate) struct Compiler {
    raw: ash::Device,
    cache: vk::PipelineCache,
    state: Mutex<State>,
}

#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct Call {
    pub thread: std::thread::ThreadId,
    pub nanos: u64,
    pub cpus: Option<(usize, usize)>,
    pub beside: usize,
    pub warm: bool,
}
#[cfg(test)]
pub(crate) fn cpu() -> Option<usize> {
    #[cfg(any(target_os = "android", target_os = "linux"))]
    return Some(rustix::thread::sched_getcpu());
    #[cfg(not(any(target_os = "android", target_os = "linux")))]
    None
}
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Turn {
    #[default]
    Free,
    First,
    Second,
}
#[cfg(test)]
pub(crate) struct Returned<'a>(Option<(&'a Compiler, u64)>);
#[cfg(test)]
impl Drop for Returned<'_> {
    fn drop(&mut self) {
        if let Some((compiler, batch)) = self.0 {
            compiler.lock().rows.0.signal(0, batch).unwrap();
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Dealt {
    pub fault: Option<vk::Result>,
    #[cfg(test)]
    pub panics: bool,
    #[cfg(test)]
    pub feedback: Option<(
        vk::PipelineCreationFeedbackFlags,
        vk::PipelineCreationFeedbackFlags,
    )>,
    #[cfg(test)]
    pub turn: Turn,
}
pub(crate) struct Made {
    ticket: Option<u64>,
    by: Arc<Compiler>,
}
impl Made {
    fn take(&mut self, q: &mut Job) -> vk::Pipeline {
        let ticket = self.ticket.take().unwrap();
        let raw = self.by.lock().rows.0.claim(0, ticket, q).unwrap();
        assert_ne!(raw, 0, "missing provisional pipeline");
        vk::Pipeline::from_raw(raw)
    }
}
impl Drop for Made {
    fn drop(&mut self) {
        if self.ticket.is_some() {
            let mut q = [0; 6];
            let raw = self.take(&mut q);
            assert_eq!(self.by.lock().step(&mut q, 3, 0, 0), 4);
            raw.destroy(&self.by.raw);
            assert_eq!(self.by.lock().step(&mut q, 5, 0, 0), 0);
        }
    }
}
impl Compiler {
    pub(super) fn new(raw: ash::Device, cache: vk::PipelineCache) -> Self {
        let mut rows = Session::new(1).unwrap();
        rows.create(0).unwrap();
        Self {
            raw,
            cache,
            state: Mutex::new(State {
                rows: Rows(rows),
                totals: [0; 4],
                #[cfg(test)]
                threads: vec![],
            }),
        }
    }
    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }
    pub(crate) fn with_session<T>(&self, f: impl FnOnce(&mut Session) -> T) -> T {
        f(&mut self.lock().rows.0)
    }
    pub fn create(self: &Arc<Self>, info: vk::GraphicsPipelineCreateInfo<'_>) -> Result<Made> {
        self.call(info, 0)
    }
    pub fn warm(self: &Arc<Self>, info: vk::GraphicsPipelineCreateInfo<'_>) -> Result<Made> {
        self.call(info, 1)
    }
    fn call(self: &Arc<Self>, info: vk::GraphicsPipelineCreateInfo<'_>, warm: u32) -> Result<Made> {
        let mut q = [0; 6];
        let (ticket, cache) = {
            let mut s = self.lock();
            let flags = s.rows.0.flags(0, warm).unwrap();
            let code = (flags >> 32) as i32;
            let cache = match s.step(&mut q, 0, code, flags) {
                0 => {
                    s.rows.0.observe(0, warm, q[2] as i32).unwrap();
                    return Err(vk::Result::from_raw(q[2] as i32));
                }
                1 => self.cache,
                2 => vk::PipelineCache::null(),
                _ => unreachable!(),
            };
            let ticket = s
                .rows
                .0
                .begin(0, info.render_pass.as_raw(), warm, cfg!(test).into())
                .unwrap();
            assert_ne!(ticket, 0, "cannot reserve pipeline ticket");
            (ticket, cache)
        };
        #[cfg(test)]
        let (from, started) = {
            if self.lock().rows.0.waiting(0, 0).unwrap() {
                let ms = self.lock().rows.0.wait_ms(0).unwrap();
                let until = std::time::Instant::now() + std::time::Duration::from_millis(ms);
                while self
                    .lock()
                    .rows
                    .0
                    .waiting(0, (std::time::Instant::now() >= until).into())
                    .unwrap()
                {
                    std::thread::yield_now()
                }
            }
            (cpu(), std::time::Instant::now())
        };
        // SAFETY: the prepared layout and shader handles remain live until collection.
        // Publish the final counters, log entry and loss in one critical
        // section. Never hold the owner lock over a driver call.
        let (op, mut s) = unsafe {
            match self.raw.create_graphics_pipelines(cache, &[info], None) {
                Ok(p) => {
                    let mut s = self.lock();
                    let code = s
                        .rows
                        .0
                        .reply(0, ticket, p[0].as_raw(), 0)
                        .unwrap()
                        .try_into()
                        .unwrap();
                    (s.step(&mut q, 1, code, 0), s)
                }
                Err((partial, e)) => {
                    let mut s = self.lock();
                    let code = s
                        .rows
                        .0
                        .reply(0, ticket, 0, e.as_raw())
                        .unwrap()
                        .try_into()
                        .unwrap();
                    let mut op = s.step(&mut q, 1, code, partial.len() as _);
                    let mut handles = partial.into_iter();
                    while op == 3 {
                        drop(s);
                        self.raw.destroy_pipeline(handles.next().unwrap(), None);
                        s = self.lock();
                        op = s.step(&mut q, 2, 0, 0);
                    }
                    assert!(handles.next().is_none());
                    (op, s)
                }
            }
        };
        #[cfg(test)]
        let (nanos, to, id) = (
            started.elapsed().as_nanos() as u64,
            cpu(),
            std::thread::current().id(),
        );
        #[cfg(test)]
        let (thread, begin, end) = {
            // ThreadId is opaque. Intern only the OS identity on the host.
            let i = s.threads.iter().position(|v| *v == id).unwrap_or_else(|| {
                s.threads.push(id);
                s.threads.len() - 1
            });
            (
                i as u64,
                from.map_or(u32::MAX, |v| v as u32),
                to.map_or(u32::MAX, |v| v as u32),
            )
        };
        #[cfg(not(test))]
        let (thread, nanos, begin, end) = (0, 0, 0, 0);
        let mut receipt = [0; 2];
        assert!(
            s.rows
                .0
                .finish(0, ticket, thread, nanos, begin, end, &mut receipt)
                .unwrap()
        );
        s.rows.0.observe(0, warm, receipt[1] as i32).unwrap();
        match op {
            0 => Err(vk::Result::from_raw(receipt[1] as i32)),
            10 => Ok(Made {
                ticket: Some(ticket),
                by: self.clone(),
            }),
            _ => unreachable!(),
        }
    }

    #[cfg(test)]
    pub fn turn(&self, turn: Turn) -> Returned<'_> {
        let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            let mut s = self.lock();
            match s
                .rows
                .0
                .turn(0, turn as _, (std::time::Instant::now() >= until).into())
                .unwrap()
            {
                0 => {
                    drop(s);
                    std::thread::yield_now()
                }
                1 => return Returned(None),
                2 => return Returned(Some((self, s.rows.0.current(0).unwrap()))),
                _ => {
                    drop(s);
                    panic!("no first compilation")
                }
            }
        }
    }
    #[cfg(test)]
    pub fn live(&self) -> [i64; 2] {
        let s = self.lock();
        [s.totals[2] as _, s.totals[3] as _]
    }
}
impl Context {
    pub fn compiler(&self) -> Arc<Compiler> {
        #[cfg(test)]
        self.compiler
            .lock()
            .rows
            .0
            .batch(0, self.trace.borrow().no_cache.into())
            .unwrap();
        self.compiler.clone()
    }
    pub fn deal_pipeline(&self) -> Dealt {
        #[cfg(test)]
        {
            let script = self.trace.borrow_mut().pipeline();
            let d = script.unwrap_or_default();
            let op = self
                .compiler
                .lock()
                .rows
                .0
                .injection(
                    0,
                    script.is_some().into(),
                    d.fault.is_some().into(),
                    d.panics.into(),
                )
                .unwrap();
            if op == 2 {
                crate::trace::injected()
            }
            if op != 0 {
                return d;
            }
        }
        Dealt {
            fault: self.inject(Point::Pipeline).err(),
            ..Default::default()
        }
    }
    pub fn warming_lost(&self) -> bool {
        self.compiler.lock().rows.0.lost(0).unwrap() != 0
    }
    #[cfg(test)]
    pub fn deal_warming(&self, nth: u64, result: vk::Result) {
        crate::trace::injected();
        assert!(
            self.compiler
                .lock()
                .rows
                .0
                .deal(0, nth, result.as_raw())
                .unwrap()
        );
    }
    #[cfg(test)]
    pub fn warming_calls(&self) -> u64 {
        self.compiler.lock().totals[1]
    }
    pub fn spawn_fault(&self) -> std::io::Result<()> {
        #[cfg(test)]
        if self.trace.borrow_mut().spawn() {
            crate::trace::injected();
            return Err(std::io::ErrorKind::WouldBlock.into());
        }
        Ok(())
    }
    pub fn own_pipeline(self: &Rc<Self>, mut made: Made) -> Owned<vk::Pipeline> {
        let mut q = [0; 6];
        let raw = made.take(&mut q);
        assert_eq!(made.by.lock().step(&mut q, 4, 0, 0), 5);
        Owned::new(raw, self)
    }
    #[cfg(test)]
    pub(super) fn released_pipeline(&self) {
        assert_eq!(self.compiler.lock().step(&mut [0; 6], 9, 0, 0), 0);
    }
    #[cfg(test)]
    pub fn live_pipelines(&self) -> i64 {
        self.compiler.live()[0]
    }
    #[cfg(test)]
    pub fn pipeline_call_ms(&self) -> f64 {
        self.compiler.lock().rows.0.millis(0).unwrap()
    }
    #[cfg(test)]
    pub fn pipeline_calls(&self) -> Vec<Call> {
        let mut s = self.compiler.lock();
        (0..s.rows.0.count(0).unwrap())
            .map(|i| {
                let mut r = [0; 6];
                assert!(s.rows.0.read(0, i, &mut r).unwrap());
                let cpu = |v: u64| (v != u32::MAX as u64).then_some(v as usize);
                Call {
                    thread: s.threads[r[0] as usize],
                    nanos: r[1],
                    cpus: cpu(r[2]).zip(cpu(r[3])),
                    beside: r[4] as _,
                    warm: r[5] != 0,
                }
            })
            .collect()
    }
    #[cfg(test)]
    pub fn meet_pipeline_calls(&self, count: usize, wait: std::time::Duration) {
        self.compiler
            .lock()
            .rows
            .0
            .meet(
                0,
                count.try_into().unwrap_or(u32::MAX),
                wait.as_millis() as _,
            )
            .unwrap();
    }
    pub fn cache_data(&self, limit: usize) -> Result<std::result::Result<Vec<u8>, usize>> {
        let read = self.raw.fp_v1_0().get_pipeline_cache_data;
        let mut q = [0; 6];
        let mut bytes = Vec::<u8>::new();
        let mut n = 0;
        let mut action = self.compiler.lock().step(&mut q, 6, 0, limit as _);
        loop {
            let ptr = match action {
                0 => return Err(vk::Result::from_raw(q[2] as i32)),
                6 => std::ptr::null_mut(),
                7 => {
                    bytes.resize(q[4] as usize, 0);
                    bytes.as_mut_ptr().cast()
                }
                8 => return Ok(Err(q[4] as _)),
                9 => {
                    bytes.truncate(q[4] as _);
                    return Ok(Ok(bytes));
                }
                _ => unreachable!(),
            };
            // SAFETY: the cache is live and quiescent. The size query
            // precedes the call with a buffer of exactly that size.
            let answer = unsafe { read(self.raw.handle(), self.cache, &mut n, ptr) };
            action = self
                .compiler
                .lock()
                .step(&mut q, action + 1, answer.as_raw(), n as _);
        }
    }
}
