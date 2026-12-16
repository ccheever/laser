// The stock arm uses the pinned Registrar::displayed_tick and its writer.
// Every arm hands the complete slice to the same opaque byte consumer.
#![allow(dead_code)]
use std::{hint::black_box, mem::size_of, time::Instant};
mod k {
    include!(concat!(env!("OUT_DIR"), "/joined-abi/joined.rs"));
}
#[derive(Clone, Copy)]
pub struct Tick(pub u64);
mod gpu {
    use super::black_box;
    pub const GLOBALS_BYTES: u64 = 336;
    pub struct Writer(pub [u8; 352], pub u64);
    pub struct Gpu;
    impl Gpu {
        #[inline(never)]
        pub fn globals(&mut self, writer: &mut Writer, bytes: &[u8]) {
            writer.0.copy_from_slice(black_box(bytes));
            writer.1 = writer.1.rotate_left(7)
                ^ u64::from_le_bytes(writer.0[336..344].try_into().unwrap())
                ^ u64::from(writer.0[345])
                ^ u64::from(writer.0[344]);
        }
    }
}
use gpu::{Gpu, Writer};
mod stock {
    include!(concat!(env!("OUT_DIR"), "/stock_time.rs"));
}
struct Registered {
    time: Option<&'static stock::Uniform>,
}
struct Registrar<'a> {
    registered: &'a mut Registered,
}

#[inline(never)]
fn flat(tick: Tick, phase: f32, base: &[u8], dst: &mut [u8]) -> bool {
    if base.len().checked_add(16) != Some(dst.len()) {
        return false;
    }
    let (prefix, out) = dst.split_at_mut(base.len());
    prefix.copy_from_slice(base);
    include!(concat!(env!("OUT_DIR"), "/tail.rs"));
    true
}

fn run<const ARM: usize>() -> (u128, u64, [u8; 352]) {
    let mut original = Registered { time: None };
    Registrar {
        registered: &mut original,
    }
    .displayed_tick();
    let write = black_box(original.time.unwrap().write);
    let mut r = k::rc_registration_new(43, 0).unwrap();
    let mut state = k::rc_uniform_new().unwrap();
    assert!(k::rc_registration_set(&mut r, 0, true).unwrap());
    let width = k::rc_uniform_publish(&mut state, r, 336).unwrap();
    assert_eq!(width, 352);
    let mut w = Writer([0; 352], 0);
    let mut gpu = Gpu;
    let base = black_box([137; 336]);
    let start = Instant::now();
    for i in 0..131072u64 {
        let tick = Tick(black_box(i * 65537));
        let phase = black_box([0f32, 0.5, 0.75, 1.0][(i & 3) as usize]);
        if ARM == 0 {
            write(&mut gpu, &mut w, tick, phase, &base)
        } else {
            let mut buf = [0; 352];
            let dst = &mut buf[..width as usize];
            assert!(if ARM == 1 {
                k::rc_displayed_tick(state, tick.0, phase.to_bits(), &base, dst).unwrap()
            } else {
                flat(tick, phase, &base, dst)
            });
            gpu.globals(&mut w, dst);
        }
    }
    (start.elapsed().as_nanos(), w.1, w.0)
}
fn main() {
    eprintln!(
        "K registration {} writer {} Rust hook {} writer {} buffer {}",
        size_of::<k::RcRegistrationState>(),
        size_of::<k::RcUniformState>(),
        size_of::<Registered>(),
        size_of::<stock::Write>(),
        size_of::<[u8; 352]>()
    );
    let mut expected = None;
    println!("round,first,stock_ns,k_ns,equivalent_ns,digest");
    for i in 0..24 {
        let mut times = [0; 3];
        for offset in 0..3 {
            let j = (i + offset) % 3;
            let (n, digest, bytes) = match j {
                0 => run::<0>(),
                1 => run::<1>(),
                _ => run::<2>(),
            };
            assert_eq!((digest, bytes), *expected.get_or_insert((digest, bytes)));
            times[j] = n;
        }
        if i >= 3 {
            println!(
                "{},{},{},{},{},{}",
                i - 3,
                i % 3,
                times[0],
                times[1],
                times[2],
                expected.unwrap().0
            );
        }
    }
}
