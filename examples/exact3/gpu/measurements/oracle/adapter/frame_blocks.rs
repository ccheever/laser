#[path = "gpu.rs"]
mod gpu;
use exact_gpu_device::*;
pub(super) use gpu::{drain, first, spread};
pub(super) fn block(d: &mut dyn Device, f: &Frame, n: u64, serial: &mut u64) -> [f64; 3] {
    gpu::timed(d, f, n, serial, super::ffi::thread_cpu_ns)
}
