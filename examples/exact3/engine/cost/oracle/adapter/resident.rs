use exact_engine_cost::ffi;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, Ordering};

pub static WIRED: AtomicBool = AtomicBool::new(false);
const PAGE: usize = 16384;
pub struct Resident {
    lock: AtomicBool,
    pools: UnsafeCell<[u64; 47]>,
}
unsafe impl Sync for Resident {}
impl Resident {
    const fn new() -> Self {
        Self {
            lock: AtomicBool::new(false),
            pools: UnsafeCell::new([0; 47]),
        }
    }
    fn with<T>(&self, f: impl FnOnce(&mut [u64]) -> T) -> T {
        while self
            .lock
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            std::hint::spin_loop();
        }
        let v = f(unsafe { &mut *self.pools.get() });
        self.lock.store(false, Ordering::Release);
        v
    }
}

#[global_allocator]
static RESIDENT: Resident = Resident::new();

#[allow(dead_code)]
pub fn asked() -> usize {
    RESIDENT.with(|p| ffi::ec_asked(p).unwrap() as usize)
}
#[allow(dead_code)]
pub fn waiting(size: usize) -> usize {
    RESIDENT.with(|p| {
        let mut state = [0, 0];
        let mut more = ffi::ec_waiting(p, size as u64, 0, true, &mut state).unwrap();
        while more {
            let next = unsafe { *(state[0] as *const u64) };
            more = ffi::ec_waiting(p, size as u64, next, false, &mut state).unwrap();
        }
        state[1] as usize
    })
}
fn class(size: usize, align: usize) -> (usize, usize) {
    let c = ffi::ec_class(size as u64, align as u64).unwrap() as usize;
    (c, 16 << c)
}

unsafe fn platform(size: usize) -> *mut u8 {
    let at = System.alloc(Layout::from_size_align_unchecked(size, PAGE));
    #[cfg(unix)]
    if ffi::ec_wire(WIRED.load(Ordering::Relaxed), !at.is_null(), true).unwrap() {
        extern "C" {
            fn mlock(addr: *const std::ffi::c_void, len: usize) -> i32;
        }
        mlock(at.cast(), size);
    }
    at
}

unsafe impl GlobalAlloc for Resident {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        self.with(|p| {
            let mut reply = [0, 0];
            let mut op = 0;
            let mut v = 0;
            loop {
                match ffi::ec_resident(p, op, l.size() as u64, l.align() as u64, v, &mut reply)
                    .unwrap()
                {
                    0 => return reply[0] as *mut u8,
                    1 => return System.alloc(l),
                    2 => {
                        v = platform(reply[0] as usize) as u64;
                        op = 2;
                    }
                    3 => return platform(reply[0] as usize),
                    4 => {
                        v = *(reply[0] as *const u64);
                        op = 3;
                    }
                    _ => return std::ptr::null_mut(),
                }
            }
        })
    }
    unsafe fn dealloc(&self, ptr: *mut u8, l: Layout) {
        self.with(|p| {
            let mut reply = [0, 0];
            match ffi::ec_resident(
                p,
                1,
                l.size() as u64,
                l.align() as u64,
                ptr as u64,
                &mut reply,
            )
            .unwrap()
            {
                1 => System.dealloc(ptr, l),
                5 => *(reply[0] as *mut u64) = reply[1],
                _ => std::process::abort(),
            }
        })
    }
    unsafe fn realloc(&self, ptr: *mut u8, l: Layout, size: usize) -> *mut u8 {
        let n = ffi::ec_realloc(l.size() as u64, l.align() as u64, size as u64).unwrap();
        let mut new = std::ptr::null_mut();
        let mut i = 0;
        loop {
            match ffi::ec_move(i, n, new as u64).unwrap() {
                0 => return new,
                1 => return ptr,
                2 => new = self.alloc(Layout::from_size_align_unchecked(size, l.align())),
                3 => std::ptr::copy_nonoverlapping(ptr, new, n as usize),
                4 => self.dealloc(ptr, l),
                _ => std::process::abort(),
            }
            i += 1;
        }
    }
}
