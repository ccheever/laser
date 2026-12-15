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
        if k::ce_window_waker_wake(self.closed.load(Acquire)).unwrap() {
            (self.wake)()
        }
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
    fn grow(&mut self, target: Option<&str>, registering: bool, sid: u64) {
        let mut size = [0; 2];
        assert!(k::ce_windows_reserve(
            &self.rows,
            self.pool.len() as u32,
            target.unwrap_or("").len().try_into().unwrap(),
            registering,
            sid,
            &mut size
        )
        .unwrap());
        self.rows.resize(size[0] as usize, 0);
        self.pool.resize(size[1] as usize, 0);
    }
    fn lease(&mut self, slot: u32, waker: Option<Arc<WindowWaker>>) {
        if slot == 0 {
            return;
        }
        if self.leases.len() < slot as usize {
            self.leases.resize(slot as usize, None);
        }
        if let Some(old) = std::mem::replace(&mut self.leases[slot as usize - 1], waker) {
            old.close()
        }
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
        self.scheme
            .store(k::ce_exact_app_set_app_scheme(scheme).unwrap(), Release);
        self.dispatch(origin)
    }
    pub fn auth_epoch(&self) -> u64 {
        k::ce_exact_app_auth_epoch(self.epoch.load(Acquire)).unwrap()
    }
    pub fn fence_snapshot(&self) -> (u64, String) {
        let f = self.fence.lock().expect("ExactApp fence lock poisoned");
        let mut dst = vec![0; f.header[3] as usize];
        assert_eq!(
            k::ce_exact_app_fence_snapshot(&f.header, &f.url, &mut dst).unwrap(),
            0
        );
        (f.header[1], String::from_utf8(dst).unwrap())
    }
    pub fn register_window(
        &self,
        sid: u64,
        target: Option<String>,
        wake: impl Fn() + Send + Sync + 'static,
    ) -> Arc<WindowWaker> {
        let w = WindowWaker::new(wake);
        let mut reg = self.windows.lock().expect("ExactApp windows lock poisoned");
        loop {
            let Registry { rows, pool, .. } = &mut *reg;
            let result = k::ce_exact_app_register_window(
                rows,
                pool,
                sid,
                target.is_some(),
                target.as_deref().unwrap_or("").as_bytes(),
            )
            .unwrap();
            match result >> 32 {
                0 => {
                    reg.lease(result as u32, Some(w.clone()));
                    return w;
                }
                1 => reg.grow(target.as_deref(), true, sid),
                _ => panic!("invalid target"),
            }
        }
    }
    pub fn update_window_target(&self, sid: u64, target: Option<String>) {
        let mut reg = self.windows.lock().expect("ExactApp windows lock poisoned");
        loop {
            let Registry { rows, pool, .. } = &mut *reg;
            match k::ce_exact_app_update_window_target(
                rows,
                pool,
                sid,
                target.is_some(),
                target.as_deref().unwrap_or("").as_bytes(),
            )
            .unwrap()
            {
                0 => return,
                1 => reg.grow(target.as_deref(), false, sid),
                _ => panic!("invalid target"),
            }
        }
    }
    pub fn unregister_window(&self, sid: u64) {
        let mut reg = self.windows.lock().expect("ExactApp windows lock poisoned");
        let Registry { rows, pool, .. } = &mut *reg;
        let slot = k::ce_exact_app_unregister_window(rows, pool, sid).unwrap();
        reg.lease(slot, None);
    }
    pub fn find_window_by_target(&self, target: &str) -> Option<u64> {
        let reg = self.windows.lock().expect("ExactApp windows lock poisoned");
        let mut found = [0];
        k::ce_exact_app_find_window_by_target(
            &reg.rows,
            &reg.pool,
            &reg.flags(),
            target.as_bytes(),
            &mut found,
        )
        .unwrap()
        .then_some(found[0])
    }
    pub fn window_count(&self) -> usize {
        let reg = self.windows.lock().expect("ExactApp windows lock poisoned");
        k::ce_exact_app_window_count(&reg.rows).unwrap() as usize
    }
    fn dispatch(&self, origin: u64) {
        let holds: Vec<_> = {
            let reg = self.windows.lock().expect("ExactApp windows lock poisoned");
            let mut slots = vec![0; reg.leases.len()];
            let n = k::ce_windows_collect(&reg.rows, &reg.flags(), origin, &mut slots).unwrap();
            slots[..n as usize]
                .iter()
                .map(|&s| reg.leases[s as usize - 1].as_ref().unwrap().clone())
                .collect()
        };
        for w in holds {
            w.wake()
        }
    }
    pub fn broadcast_fence(&self, origin: u64, next: String) -> u64 {
        let epoch = {
            let mut f = self.fence.lock().expect("ExactApp fence lock poisoned");
            let Fence { header, url } = &mut *f;
            url.resize(next.len(), 0);
            assert_eq!(
                k::ce_exact_app_broadcast_fence(header, url, next.as_bytes()).unwrap(),
                0
            );
            self.epoch.store(header[1], Release);
            header[1]
        };
        self.dispatch(origin);
        epoch
    }
}
