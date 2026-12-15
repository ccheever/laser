// Reuse the exact resolve_timestamps function with a deterministic native
// range operation. A missing NSData and a short byte reply are distinct.
#![allow(non_snake_case, unsafe_code)]
use std::cell::Cell;
use std::io::Write;

#[path = "gm_resolve.rs"]
mod reference;
#[allow(dead_code, unused_imports)]
mod k {
    include!(concat!(env!("GM_WORK"), "/abi/counter.rs"));
}

type ProtocolObject<T> = T;
trait MTLCounterSampleBuffer {
    fn sampleCount(&self) -> usize;
    unsafe fn resolveCounterRange(&self, range: objc2_foundation::NSRange) -> Option<&[u8]>;
}
struct Counter {
    count: usize,
    payload: Option<Vec<u8>>,
    request: Cell<Option<usize>>,
}
impl MTLCounterSampleBuffer for Counter {
    fn sampleCount(&self) -> usize {
        self.count
    }
    unsafe fn resolveCounterRange(&self, range: objc2_foundation::NSRange) -> Option<&[u8]> {
        assert_eq!(range.location, 0);
        assert_eq!(self.request.replace(Some(range.length)), None);
        self.payload.as_deref()
    }
}

#[test]
fn resolve() {
    let mut f = super::gm_oracle::vector_file("counter.tsv");
    let mut seed = 0x172c7c5b8;
    let mut valid = 0;
    for trial in 0..1_000_000 {
        let mut next = || super::gm_oracle::rng(&mut seed);
        let n = (next() % 17) as usize;
        let capacity = match trial % 4 {
            0 => n,
            1 => n + 1,
            2 => n.saturating_sub(1),
            _ => 32,
        };
        let size = match trial % 7 {
            1 => n * 8 + 1,
            2 => (n * 8).saturating_sub(1),
            3 => n * 8 + 8,
            _ => n * 8,
        };
        let bytes: Vec<u8> = (0..size).map(|_| next() as u8).collect();
        let b = Counter {
            count: capacity,
            payload: (trial % 11 != 0).then_some(bytes),
            request: Cell::new(None),
        };
        let rust = reference::resolve_timestamps(&b, n);
        let authorized = k::gm_counter_query(n as u64).unwrap()
            && k::gm_counter_range(n as u64, capacity as u64).unwrap();
        assert_eq!(
            authorized.then_some(n),
            b.request.get(),
            "trial {trial}: {n}/{capacity}"
        );
        if let (true, Some(bytes)) = (authorized, b.payload.as_ref()) {
            assert_eq!(
                k::gm_counter_words(n as u32, bytes.len() as u64).unwrap() as usize,
                rust.as_ref().map_or(0, Vec::len),
                "trial {trial}: {n}/{capacity} {bytes:?}"
            );
        }
        let mut dst = vec![u64::MAX; n];
        let ok = authorized
            && b.payload
                .as_ref()
                .is_some_and(|p| k::gm_counter_decode(p, &mut dst).unwrap());
        assert_eq!(
            ok.then_some(&dst),
            rust.as_ref(),
            "trial {trial}: {n}/{capacity} {:?}",
            b.payload
        );
        if !ok {
            assert!(dst.iter().all(|&v| v == u64::MAX));
        }
        valid += usize::from(ok);
        if trial < 96 {
            let payload = b.payload.as_deref().unwrap_or_default();
            write!(
                f,
                "{n} {capacity} {} {} {} {}",
                u8::from(b.payload.is_some()),
                u8::from(authorized),
                u8::from(ok),
                payload.len()
            )
            .unwrap();
            for byte in payload {
                write!(f, " {byte}").unwrap();
            }
            for word in rust.unwrap_or_default() {
                write!(f, " {word}").unwrap();
            }
            writeln!(f).unwrap();
        }
    }
    println!("counter inputs {} valid {valid}", 1_000_000);
}
