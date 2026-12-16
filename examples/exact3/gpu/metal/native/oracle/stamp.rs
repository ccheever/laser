#![allow(non_snake_case, unused_unsafe)]
use std::cell::RefCell;

type ProtocolObject<T> = T;
trait MTLCounterSampleBuffer {}
struct Token;
impl MTLCounterSampleBuffer for Token {}
#[derive(Default)]
struct MTLComputePassDescriptor(RefCell<Vec<usize>>);
impl MTLComputePassDescriptor {
    fn sampleBufferAttachments(&self) -> &Self {
        self.0.borrow_mut().extend([1, 0]);
        self
    }
    fn objectAtIndexedSubscript(&self, slot: usize) -> &Self {
        self.0.borrow_mut().extend([2, slot]);
        self
    }
    fn setSampleBuffer(&self, buffer: Option<&dyn MTLCounterSampleBuffer>) {
        self.0.borrow_mut().extend([3, buffer.is_some() as usize]);
    }
    fn setStartOfEncoderSampleIndex(&self, index: usize) {
        self.0.borrow_mut().extend([4, index]);
    }
    fn setEndOfEncoderSampleIndex(&self, index: usize) {
        self.0.borrow_mut().extend([5, index]);
    }
}
mod reference {
    include!("reference_stamp.rs");
}
fn main() {
    let mut seed = 0x9b6b1823u32;
    for i in 0..64 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let start = match i {
            0 => 0,
            1 => 4094,
            2 => usize::MAX - 1,
            _ => (seed & 4094) as usize,
        };
        let desc = MTLComputePassDescriptor::default();
        reference::attach_compute_timestamps(&desc, &Token, start, start + 1);
        print!("stamp {start} {}", start + 1);
        for word in desc.0.into_inner() {
            print!(" {word}");
        }
        println!();
    }
}
