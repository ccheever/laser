use ce_windows::ffi as k;
use ce_windows::serde_json::{self, json, Value};
use exact_plan::Plan;
use std::sync::atomic::{
    AtomicU64, AtomicU8,
    Ordering::{Acquire, Release},
};
use std::sync::{Arc, Mutex};

include!("fields.rs");
include!("navigation.rs");
include!("driver.rs");
include!("engine.rs");

pub struct WindowWaker {
    closed: AtomicU8,
    wake: Box<dyn Fn() + Send + Sync>,
}
impl WindowWaker {
    pub fn new(wake: impl Fn() + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Self {
            closed: AtomicU8::new(k::ce_window_waker_new().unwrap()),
            wake: Box::new(wake),
        })
    }
    pub fn close(&self) {
        self.closed
            .store(k::ce_window_waker_close().unwrap(), Release)
    }
    pub fn is_closed(&self) -> bool {
        k::ce_window_waker_is_closed(self.closed.load(Acquire)).unwrap()
    }
    pub fn wake(&self) {
        drive(op::WAKE, 0, |request, _, _| {
            match request {
                op::SAMPLE => return Ok((self.closed.load(Acquire) as u64, 0)),
                op::INVOKE => (self.wake)(),
                _ => unreachable!(),
            }
            Ok((0, 0))
        })
        .unwrap();
    }
}

#[derive(Default)]
struct Registry {
    rows: Vec<u64>,
    pool: Vec<u8>,
    leases: Vec<Option<Arc<WindowWaker>>>,
}
impl Registry {
    fn flags(&self) -> Vec<u8> {
        self.leases
            .iter()
            .map(|w| w.as_ref().map_or(1, |w| w.closed.load(Acquire)))
            .collect()
    }
    fn trim(&mut self) {
        let header = self.rows.first().copied().unwrap_or_default();
        let n = header as u32;
        let live = if n == 0 { 0 } else { 1 + 3 * n };
        let rows = k::ce_windows_trim(self.rows.len() as u32, live).unwrap();
        let pool = k::ce_windows_trim(self.pool.len() as u32, (header >> 32) as u32).unwrap();
        if (rows as usize) < self.rows.len() {
            self.rows.truncate(rows as usize);
            self.rows.shrink_to_fit();
        }
        if (pool as usize) < self.pool.len() {
            self.pool.truncate(pool as usize);
            self.pool.shrink_to_fit();
        }
        if (k::ce_windows_trim(self.leases.capacity() as u32, n).unwrap() as usize)
            < self.leases.capacity()
        {
            self.leases.shrink_to_fit();
        }
    }
    fn grow(&mut self, target: Option<&str>, registering: bool, sid: u64) -> Completion {
        let mut size = [0; 2];
        if !k::ce_windows_reserve(
            &self.rows,
            self.pool.len() as u32,
            target.unwrap_or("").len().try_into().unwrap(),
            registering,
            sid,
            &mut size,
        )
        .unwrap()
        {
            return Err(2);
        }
        self.rows.resize(size[0] as usize, 0);
        self.pool.resize(size[1] as usize, 0);
        Ok((0, 0))
    }
}

struct Fence {
    header: [u64; 4],
    url: Vec<u8>,
}

pub struct ExactApp {
    plans: [Arc<Plan>; 1],
    plan_slot: u32,
    scheme: AtomicU8,
    epoch: AtomicU64,
    fence: Mutex<Fence>,
    windows: Mutex<Registry>,
}
impl ExactApp {
    pub fn new(plan: impl Into<Arc<Plan>>) -> Arc<Self> {
        let mut header = [0; 4];
        let mut url = vec![0];
        assert!(k::ce_exact_app_new(&mut header, &mut url, 1).unwrap());
        Arc::new(Self {
            plans: [plan.into()],
            plan_slot: k::ce_exact_app_plan(&header).unwrap(),
            scheme: AtomicU8::new(header[2] as u8),
            epoch: AtomicU64::new(header[1]),
            fence: Mutex::new(Fence { header, url }),
            windows: Mutex::default(),
        })
    }
    pub fn plan(&self) -> &Arc<Plan> {
        &self.plans[self.plan_slot as usize - 1]
    }
    pub fn app_scheme(&self) -> u8 {
        k::ce_exact_app_app_scheme(self.scheme.load(Acquire)).unwrap()
    }
    pub fn set_app_scheme(&self, origin: u64, scheme: u8) {
        self.execute(op::SCHEME, origin, None, None, scheme);
    }
    pub fn auth_epoch(&self) -> u64 {
        k::ce_exact_app_auth_epoch(self.epoch.load(Acquire)).unwrap()
    }
    pub fn fence_snapshot(&self) -> (u64, String) {
        let (epoch, url, _) = self.execute(op::SNAPSHOT, 0, None, None, 0);
        (epoch, url.unwrap())
    }
    pub fn register_window(
        &self,
        sid: u64,
        target: Option<String>,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Arc<WindowWaker> {
        let w = WindowWaker::new(wake);
        self.execute(op::REGISTER, sid, target.as_deref(), Some(w.clone()), 0);
        w
    }
    pub fn update_window_target(&self, sid: u64, target: Option<String>) {
        self.execute(op::UPDATE, sid, target.as_deref(), None, 0);
    }
    pub fn unregister_window(&self, sid: u64) {
        self.execute(op::REMOVE, sid, None, None, 0);
    }
    pub fn find_window_by_target(&self, target: &str) -> Option<u64> {
        self.execute(op::FIND, 0, Some(target), None, 0).2
    }
    pub fn window_count(&self) -> usize {
        self.execute(op::COUNT, 0, None, None, 0).0 as usize
    }
    pub fn broadcast_fence(&self, origin: u64, next: String) -> u64 {
        self.execute(op::BROADCAST, origin, Some(&next), None, 0).0
    }
    fn execute(
        &self,
        job: u32,
        sid: u64,
        target: Option<&str>,
        mut new: Option<Arc<WindowWaker>>,
        scheme: u8,
    ) -> (u64, Option<String>, Option<u64>) {
        let bytes = target.unwrap_or_default().as_bytes();
        let mut reg = None;
        let mut fence = None;
        let mut old = None;
        let mut slots = Vec::new();
        let mut held: Vec<Option<Arc<WindowWaker>>> = Vec::new();
        let mut url_copy = None;
        let mut id = [0];
        let result = drive(job, 0, |request, handle, payload| {
            let mut value = 0;
            match request {
                op::WINDOWS_LOCK => {
                    reg = Some(self.windows.lock().expect("ExactApp windows lock poisoned"))
                }
                op::WINDOWS_UNLOCK => {
                    reg.as_mut().unwrap().trim();
                    drop(reg.take());
                }
                op::FENCE_LOCK => {
                    fence = Some(self.fence.lock().expect("ExactApp fence lock poisoned"))
                }
                op::FENCE_UNLOCK => drop(fence.take()),
                op::REGISTER => {
                    let Registry { rows, pool, .. } = &mut **reg.as_mut().unwrap();
                    value =
                        k::ce_exact_app_register_window(rows, pool, sid, target.is_some(), bytes)
                            .unwrap();
                }
                op::UPDATE => {
                    let Registry { rows, pool, .. } = &mut **reg.as_mut().unwrap();
                    value = (k::ce_exact_app_update_window_target(
                        rows,
                        pool,
                        sid,
                        target.is_some(),
                        bytes,
                    )
                    .unwrap() as u64)
                        << 32;
                }
                op::RESERVE => return reg.as_mut().unwrap().grow(target, job == op::REGISTER, sid),
                op::REMOVE => {
                    let Registry { rows, pool, .. } = &mut **reg.as_mut().unwrap();
                    value = k::ce_exact_app_unregister_window(rows, pool, sid).unwrap() as u64;
                }
                op::EXCHANGE => {
                    let leases = &mut reg.as_mut().unwrap().leases;
                    let i = handle as usize;
                    if leases.len() < i {
                        leases.resize(i, None)
                    }
                    old = if job == op::REMOVE {
                        leases.swap_remove(i - 1)
                    } else {
                        std::mem::replace(&mut leases[i - 1], new.take())
                    };
                    value = old.is_some() as u64;
                }
                op::CLOSE => old.take().unwrap().close(),
                op::FIND => {
                    let r = reg.as_ref().unwrap();
                    value = k::ce_exact_app_find_window_by_target(
                        &r.rows,
                        &r.pool,
                        &r.flags(),
                        bytes,
                        &mut id,
                    )
                    .unwrap() as u64;
                }
                op::COUNT => {
                    value =
                        k::ce_exact_app_window_count(&reg.as_ref().unwrap().rows).unwrap() as u64
                }
                op::SCHEME => self
                    .scheme
                    .store(k::ce_exact_app_set_app_scheme(scheme).unwrap(), Release),
                op::SNAPSHOT => {
                    let f = fence.as_ref().unwrap();
                    let mut dst = vec![0; f.header[3] as usize];
                    let status =
                        k::ce_exact_app_fence_snapshot(&f.header, &f.url, &mut dst).unwrap();
                    if status != 0 {
                        return Err(status);
                    }
                    url_copy = Some((f.header[1], String::from_utf8(dst).unwrap()));
                }
                op::BROADCAST => {
                    let Fence { header, url } = &mut **fence.as_mut().unwrap();
                    url.resize(bytes.len(), 0);
                    let status = k::ce_exact_app_broadcast_fence(header, url, bytes).unwrap();
                    if status != 0 {
                        return Err(status);
                    }
                    value = header[1];
                }
                op::PUBLISH => self.epoch.store(fence.as_ref().unwrap().header[1], Release),
                op::COLLECT => {
                    let r = reg.as_ref().unwrap();
                    slots.resize(r.leases.len(), 0);
                    let n = k::ce_windows_collect(&r.rows, &r.flags(), sid, &mut slots).unwrap();
                    return Ok((n as u64, slots.len() as u64));
                }
                op::RETAIN => {
                    let r = reg.as_ref().unwrap();
                    held.extend(
                        slots[..payload as usize]
                            .iter()
                            .map(|s| r.leases[*s as usize - 1].clone()),
                    );
                    value = held.len() as u64;
                }
                op::SAMPLE => {
                    value = held[handle as usize].as_ref().unwrap().closed.load(Acquire) as u64
                }
                op::INVOKE => (held[handle as usize].as_ref().unwrap().wake)(),
                op::DROP_LEASE => drop(held[handle as usize].take()),
                op::RELEASE => held.clear(),
                _ => unreachable!(),
            }
            Ok((value, 0))
        })
        .unwrap();
        let (word, url) = url_copy.map_or((result, None), |(epoch, s)| (epoch, Some(s)));
        (word, url, (result != 0).then_some(id[0]))
    }
}
