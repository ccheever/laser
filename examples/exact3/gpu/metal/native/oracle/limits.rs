// The original methods run with deterministic byte storage and a scripted
// allocation result. A rejected Rust assertion is a separate oracle outcome.
#![allow(non_snake_case, dead_code, unused_unsafe)]
use std::{cell::Cell, io::Write, ptr::NonNull};
type ProtocolObject<T> = T;
type Obj<T> = Box<T>;
trait MTLBuffer {
    fn length(&self) -> usize;
    fn ptr(&self) -> NonNull<u8>;
}
struct Storage(Box<[Cell<u8>]>);
impl MTLBuffer for Storage {
    fn length(&self) -> usize {
        self.0.len()
    }
    fn ptr(&self) -> NonNull<u8> {
        NonNull::new(self.0.as_ptr().cast_mut().cast()).unwrap()
    }
}
fn storage(n: usize) -> Storage {
    Storage((0..n).map(|i| Cell::new((i * 17 + 3) as u8)).collect())
}
fn contents(b: &dyn MTLBuffer) -> Result<NonNull<u8>, &'static str> {
    Ok(b.ptr())
}
enum MTLResourceOptions {
    StorageModePrivate,
}
trait MTLDevice {
    fn maxBufferLength(&self) -> usize;
    fn newBufferWithLength_options(
        &self,
        n: usize,
        o: MTLResourceOptions,
    ) -> Option<Obj<dyn MTLBuffer>>;
}
struct Device {
    limit: usize,
    succeed: bool,
    asked: Cell<Option<usize>>,
}
impl MTLDevice for Device {
    fn maxBufferLength(&self) -> usize {
        self.limit
    }
    fn newBufferWithLength_options(
        &self,
        n: usize,
        _: MTLResourceOptions,
    ) -> Option<Obj<dyn MTLBuffer>> {
        assert!(self.asked.replace(Some(n)).is_none());
        self.succeed
            .then(|| Box::new(storage(0)) as Obj<dyn MTLBuffer>)
    }
}
trait MTLComputeCommandEncoder {
    fn setBytes_length_atIndex(&self, _: NonNull<std::ffi::c_void>, n: usize, slot: usize);
}
struct Encoder(Cell<usize>);
impl MTLComputeCommandEncoder for Encoder {
    fn setBytes_length_atIndex(&self, _: NonNull<std::ffi::c_void>, n: usize, _: usize) {
        self.0.set(n);
    }
}
#[path = "reference_limits.rs"]
mod reference;
fn attempt<T>(f: impl FnOnce() -> T) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok()
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut f = std::io::BufWriter::new(std::io::stdout().lock());
    let mut seed = 0x132565684u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize
    };
    for (len, start, n) in [
        (0, 0, 0),
        (0, 1, 0),
        (8, 8, 0),
        (8, 8, 1),
        (9, 8, 1),
        (8, 7, 2),
        (8, usize::MAX, 1),
    ]
    .into_iter()
    .chain((0..96).map(|_| (next() % 32, next() % 32, next() % 16)))
    {
        let buf = storage(len);
        let ok = attempt(|| reference::write(&buf, start, &vec![255; n]).unwrap()).is_some();
        let read = attempt(|| reference::read_bytes(&buf, n).unwrap()).is_some();
        writeln!(f, "span {len} {start} {n} {} {}", ok as u8, read as u8).unwrap();
    }
    for (len, row, pitch, height) in [
        (0, 0, 0, 0),
        (0, 0, 1, 0),
        (12, 3, 4, 3),
        (12, 4, 4, 3),
        (12, 0, 4, 3),
        (12, 3, 4, 4),
        (12, 4, 3, 2),
        (12, 1, usize::MAX, 0),
    ]
    .into_iter()
    .chain((0..64).map(|_| (next() % 64, next() % 10, next() % 11, next() % 7)))
    {
        let buf = storage(len);
        let result = attempt(|| reference::read(&buf, row, pitch, height).unwrap());
        write!(
            f,
            "row {len} {row} {pitch} {height} {}",
            result.is_some() as u8
        )
        .unwrap();
        for x in result.unwrap_or_default() {
            write!(f, " {x}").unwrap();
        }
        writeln!(f).unwrap();
    }
    for limit in [0, 1, 8, 4096, usize::MAX] {
        for bytes in [0, 1, 7, 8, 9, 4095, 4096, 4097, usize::MAX] {
            for succeed in [false, true] {
                let d = Device {
                    limit,
                    succeed,
                    asked: Cell::new(None),
                };
                let ans = reference::private_buffer(&d, bytes);
                let outcome = match ans {
                    Ok(_) => 0,
                    Err(s) if s == "indirect scratch exceeds Metal buffer limit" => 1,
                    Err(s) if s == "Metal indirect scratch allocation failed" => 3,
                    Err(s) => panic!("unexpected {s}"),
                };
                let asked = d.asked.get();
                if let Some(q) = asked {
                    assert_eq!(q, bytes);
                }
                writeln!(
                    f,
                    "scratch {limit} {bytes} {} {} {outcome}",
                    succeed as u8,
                    asked.is_some() as u8
                )
                .unwrap();
            }
        }
    }
    macro_rules! inline {
        ($n:expr) => {{
            let enc = Encoder(Cell::new(0));
            let ok = attempt(|| reference::compute_set_bytes(&enc, 3, &[42u8; $n])).is_some();
            if ok {
                assert_eq!(enc.0.get(), $n);
            }
            writeln!(f, "inline {} {}", $n, ok as u8).unwrap();
        }};
    }
    inline!(0);
    inline!(1);
    inline!(4);
    inline!(4095);
    inline!(4096);
    inline!(4097);
}
