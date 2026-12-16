// Exercise the three original SDK bodies with observable selector arguments.
#![allow(non_snake_case, non_upper_case_globals, unused_unsafe)]
use std::{cell::RefCell, ptr::NonNull};
#[path = "request_reference.rs"]
mod reference;

type ProtocolObject<T> = T;
type Obj<T> = Box<T>;
const MTLCounterDontSample: usize = usize::MAX;
trait MTLCounterSet {}
trait MTLCounterSampleBuffer {}
trait MTLDevice {
    unsafe fn sampleTimestamps_gpuTimestamp(&self, cpu: NonNull<u64>, gpu: NonNull<u64>);
    fn newCounterSampleBufferWithDescriptor_error(
        &self,
        desc: &MTLCounterSampleBufferDescriptor,
    ) -> Result<Obj<dyn MTLCounterSampleBuffer>, String>;
}

#[derive(Default)]
struct Log(RefCell<Vec<u64>>);

impl Log {
    fn push(&self, op: u64, value: usize) {
        self.0.borrow_mut().extend([op, value as u64]);
    }
    fn emit(&self, kind: u64, a: usize, b: usize) {
        print!("{kind} {a} {b}");
        for word in self.0.take() {
            print!(" {word}");
        }
        println!();
    }
}
struct Token;
impl MTLCounterSet for Token {}
impl MTLCounterSampleBuffer for Token {}
struct Device(Log, bool);
impl MTLDevice for Device {
    unsafe fn sampleTimestamps_gpuTimestamp(&self, mut cpu: NonNull<u64>, mut gpu: NonNull<u64>) {
        unsafe {
            self.0
                .0
                .borrow_mut()
                .extend([1, *cpu.as_ref(), *gpu.as_ref()]);
            *cpu.as_mut() = u64::MAX - 3;
            *gpu.as_mut() = 0x100000007;
        }
    }
    fn newCounterSampleBufferWithDescriptor_error(
        &self,
        desc: &MTLCounterSampleBufferDescriptor,
    ) -> Result<Obj<dyn MTLCounterSampleBuffer>, String> {
        self.0.0.replace(desc.0.0.take());
        self.0.push(6, 0);
        if self.1 {
            Ok(Box::new(Token))
        } else {
            Err("declined".into())
        }
    }
}
fn error_text(e: Option<&String>) -> String {
    e.unwrap().clone()
}
enum MTLStorageMode {
    Shared,
}
struct MTLCounterSampleBufferDescriptor(Log);
impl MTLCounterSampleBufferDescriptor {
    fn new() -> Self {
        let d = Self(Log::default());
        d.0.push(2, 0);
        d
    }
    fn setCounterSet(&self, set: Option<&dyn MTLCounterSet>) {
        self.0.push(3, set.is_some() as usize);
    }
    fn setStorageMode(&self, mode: MTLStorageMode) {
        self.0.push(4, mode as usize);
    }
    unsafe fn setSampleCount(&self, n: usize) {
        self.0.push(5, n);
    }
}

struct MTLRenderPassDescriptor(Log);
impl MTLRenderPassDescriptor {
    fn sampleBufferAttachments(&self) -> &Self {
        self.0.push(7, 0);
        self
    }
    fn objectAtIndexedSubscript(&self, slot: usize) -> &Self {
        self.0.push(8, slot);
        self
    }
    fn setSampleBuffer(&self, buffer: Option<&dyn MTLCounterSampleBuffer>) {
        self.0.push(9, buffer.is_some() as usize);
    }
    fn setStartOfVertexSampleIndex(&self, index: usize) {
        self.0.push(10, index);
    }
    fn setEndOfVertexSampleIndex(&self, index: usize) {
        self.0.push(11, index);
    }
    fn setStartOfFragmentSampleIndex(&self, index: usize) {
        self.0.push(12, index);
    }
    fn setEndOfFragmentSampleIndex(&self, index: usize) {
        self.0.push(13, index);
    }
}

fn main() {
    let device = Device(Log::default(), true);
    assert_eq!(
        reference::sample_timestamps(&device),
        (u64::MAX - 3, 0x100000007)
    );
    device.0.emit(1, 0, 0);
    for n in [2, 4, 64, 128, 256, 512, 1024, 2048, 4094, 4096] {
        for success in [false, true] {
            let d = Device(Log::default(), success);
            let result = reference::counter_sample_buffer(&d, &Token, n);
            assert_eq!(
                result.err(),
                (!success).then(|| "Metal counter sample buffer: declined".into())
            );
            d.0.emit(2, n, usize::from(success));
        }
    }
    let mut seed = 0x7d91u32;
    for i in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let start = match i {
            0 => 0,
            1 => 4094,
            _ => (seed & 4094) as usize,
        };
        let d = MTLRenderPassDescriptor(Log::default());
        reference::attach_pass_timestamps(&d, &Token, start, start + 1);
        d.0.emit(3, start, start + 1);
    }
}
