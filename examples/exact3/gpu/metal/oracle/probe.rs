// Run the original set lookup with an observable, ordered SDK iterator.
#![allow(non_snake_case, non_upper_case_globals, unused_unsafe, unsafe_code)]
use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;

#[path = "gm_probe_reference.rs"]
mod reference;

type ProtocolObject<T> = T;
type Obj<T> = Box<T>;
type Log = Rc<RefCell<Vec<(u32, bool)>>>;
enum MTLCounterSamplingPoint {
    AtStageBoundary,
}
const MTLCommonCounterSetTimestamp: bool = true;

trait MTLCounterSet {
    fn name(&self) -> Name;
}
struct Name(bool, Log);
impl Name {
    fn isEqualToString(&self, value: bool) -> bool {
        self.1.borrow_mut().push((3, self.0 == value));
        self.0 == value
    }
}
impl MTLCounterSet for Name {
    fn name(&self) -> Name {
        Name(self.0, self.1.clone())
    }
}
struct Sets {
    mask: u32,
    left: u32,
    calls: Log,
}
impl Iterator for Sets {
    type Item = Obj<dyn MTLCounterSet>;
    fn next(&mut self) -> Option<Self::Item> {
        self.calls.borrow_mut().push((2, self.left != 0));
        if self.left == 0 {
            return None;
        }
        let item = Name(self.mask & 1 != 0, self.calls.clone());
        self.mask >>= 1;
        self.left -= 1;
        Some(Box::new(item))
    }
}

trait MTLDevice {
    fn supportsCounterSampling(&self, stage: MTLCounterSamplingPoint) -> bool;
    fn counterSets(&self) -> Option<Sets>;
    fn newCounterSampleBufferWithDescriptor_error(
        &self,
        desc: &MTLCounterSampleBufferDescriptor,
    ) -> Result<Obj<dyn MTLCounterSampleBuffer>, String>;
}
struct Device {
    available: bool,
    list: bool,
    count: u32,
    mask: u32,
    calls: Log,
    message: String,
}
impl MTLDevice for Device {
    fn supportsCounterSampling(&self, _: MTLCounterSamplingPoint) -> bool {
        self.calls.borrow_mut().push((0, self.available));
        self.available
    }
    fn counterSets(&self) -> Option<Sets> {
        self.calls.borrow_mut().push((1, self.list));
        self.list.then(|| Sets {
            mask: self.mask,
            left: self.count,
            calls: self.calls.clone(),
        })
    }
    fn newCounterSampleBufferWithDescriptor_error(
        &self,
        _: &MTLCounterSampleBufferDescriptor,
    ) -> Result<Obj<dyn MTLCounterSampleBuffer>, String> {
        Err(self.message.clone())
    }
}
trait MTLCounterSampleBuffer {}
struct MTLCounterSampleBufferDescriptor;
enum MTLStorageMode {
    Shared,
}
impl MTLCounterSampleBufferDescriptor {
    fn new() -> Self {
        Self
    }
    fn setCounterSet(&self, _: Option<&dyn MTLCounterSet>) {}
    fn setStorageMode(&self, _: MTLStorageMode) {}
    unsafe fn setSampleCount(&self, _: usize) {}
}
fn error_text(error: Option<&String>) -> String {
    error.unwrap().clone()
}

#[test]
fn lookup() {
    let mut out = super::gm_oracle::vector_file("probe.tsv");
    for count in 0..=5 {
        for mask in 0..1 << count {
            let d = Device {
                available: true,
                list: true,
                count,
                mask,
                calls: Log::default(),
                message: String::new(),
            };
            for (available, list) in [(true, true), (false, true), (true, false)] {
                if !available || !list {
                    if count != 0 {
                        continue;
                    }
                }
                let device = Device {
                    available,
                    list,
                    calls: Log::default(),
                    message: String::new(),
                    ..d
                };
                let result = reference::timestamp_counter_set(&device);
                write!(out, "{}", if result.is_some() { 4 } else { 5 }).unwrap();
                for &(op, value) in device.calls.borrow().iter() {
                    write!(out, " {op} {}", u8::from(value)).unwrap();
                }
                writeln!(out).unwrap();
            }
        }
    }
    let mut errors = super::gm_oracle::vector_file("errors.tsv");
    let name = Name(true, Log::default());
    for detail in [
        "",
        "Driver rejected request",
        "échec 🖥",
        "内存不足",
        "a\0b\nc",
    ] {
        let device = Device {
            available: true,
            list: true,
            count: 1,
            mask: 1,
            calls: Log::default(),
            message: detail.to_owned(),
        };
        let err = reference::counter_sample_buffer(&device, &name, 64)
            .err()
            .unwrap();
        write!(errors, "{} {}", detail.len(), err.len()).unwrap();
        for b in detail.bytes().chain(err.bytes()) {
            write!(errors, " {b}").unwrap();
        }
        writeln!(errors).unwrap();
    }
}
