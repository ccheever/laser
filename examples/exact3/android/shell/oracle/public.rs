// Compile the same public adapter bodies as the mixed Cargo packages.
// A second invocation substitutes stock union while preserving its answer.
#![allow(dead_code, unused_imports)]
include!(concat!(env!("ASH_ABI"), "/traced.rs"));
use exact_android_shell as stock;
// valid_extent is crate-private. Compile the untouched module alongside the public rlib.
mod original_view {
    include!(concat!(env!("RUST_TREE"), "/android/shell/src/view.rs"));
}
use stock::{Input, PadButtonSample, PadAxisSample};
// Deterministic host readings make the actual clock request path portable.
mod host {
    pub mod time {
        #[derive(Clone,Copy)]
        pub enum ClockId { Realtime=1, Boottime=2, Monotonic=3 }
        pub struct Stamp { pub tv_sec:i64, pub tv_nsec:i64 }
        pub fn clock_gettime(clock:ClockId)->Stamp {
            Stamp { tv_sec:0, tv_nsec:clock as i64 }
        }
    }
}
mod reference_clock {
    include!(concat!(env!("ASH_ABI"), "/reference-clock.rs"));
}
mod mixed {
    use crate as ash;
    use super::{Input, PadButtonSample, PadAxisSample};
    use std::sync::Arc;
    include!(concat!(env!("ASH_ABI"), "/public-view.rs"));
    include!(concat!(env!("ASH_ABI"), "/public-clock.rs"));
    include!("adapter/input.rs");

    pub fn time(seconds: u64, nanos: u64) -> u64 {
        stamp_ns(seconds, nanos)
    }
    pub fn released(pads: &PadReservations) -> bool { pads.root.pins.is_empty() && pads.root.live==[0;4] }
    pub fn max_words(pads: &PadReservations) -> usize {
        pads.root.iter()
            .flat_map(|dir| dir.iter())
            .flat_map(|dir| dir.iter())
            .map(|page| page.len()).max().unwrap_or(0)
    }
}
include!(concat!(env!("ASH_ABI"), "/stock-clock.rs"));

// The altered bindings still execute K. Each result must reach the caller.
mod changed {
    mod ash {
        use crate::ffi::LaserError;
        pub fn ash_extent(w:u32,h:u32)->Result<bool,LaserError>{
            crate::ash_extent(w,h).map(|ok| !ok)
        }
        pub fn ash_derive(w:u32,h:u32,d:u32,rects:&[u32],dest:&mut [u32])->Result<bool,LaserError>{
            let ok=crate::ash_derive(w,h,d,rects,dest)?;
            // Alter every output word independently of both flag directions.
            for (i,word) in dest.iter_mut().enumerate() { *word ^= 1 << i; }
            Ok(if w==640 { ok } else { !ok })
        }
        pub fn ash_union(a: u32, b: u32) -> Result<u32, LaserError> {
            crate::ash_union(a, b).map(|word| !word)
        }
        pub fn ash_clock_request(launch:bool,step:u32)->Result<u32,LaserError>{
            crate::ash_clock_request(launch,step).map(|op|match op { 1=>2, 2=>3, 3=>1, _=>op })
        }
        pub fn ash_clock(real: u64, boot: u64) -> Result<u64, LaserError> {
            crate::ash_clock(real, boot).map(|word| word ^ 8)
        }
        pub fn ash_negative(real: u64, boot: u64) -> Result<bool, LaserError> {
            crate::ash_negative(real, boot).map(|sign| !sign)
        }
        pub fn ash_wall(offset: u64, boot: u64) -> Result<u64, LaserError> {
            crate::ash_wall(offset, boot).map(|wall| wall ^ 32)
        }
        pub fn ash_nanos(sec: u64, ns: u64, stamp: &mut [u64]) -> Result<u32, LaserError> {
            let code = crate::ash_nanos(sec, ns, stamp)?;
            stamp[0] ^= 16;
            Ok(match code { 1 => 2, 2 => 1, other => other })
        }
        pub fn ash_register(done: u32, success: bool) -> Result<i32, LaserError> {
            crate::ash_register(done, success).map(|code| !code)
        }
    }
    include!(concat!(env!("ASH_ABI"), "/public-view.rs"));
    include!(concat!(env!("ASH_ABI"), "/public-clock.rs"));
    include!(concat!(env!("ASH_ABI"), "/public-register.rs"));

    pub fn verify() {
        // Changed request cycles 1,2,3 and stamp_ns flips bit 4.
        assert_eq!(boottime_ns(),19,"clock request discarded the boot reply");
        assert_eq!(monotonic_ns(),17,"clock request discarded the monotonic reply");
        let launch=LaunchClock::for_activity();
        assert_eq!(launch.0,18u64.wrapping_sub(19)^8,"clock request discarded the launch reply");
        assert_eq!(launch.stamps(),(launch.0.wrapping_add(19)^32,17),"clock request discarded the stamp pair");
        for (real, boot) in [(7u64, 2u64), (0, 5), (u64::MAX, 1)] {
            let clock = LaunchClock::start(|| (real, boot));
            let low = real.wrapping_sub(boot) ^ 8;
            assert_eq!(clock.0, low, "start discarded the changed K offset");
            assert_eq!(clock.1, real >= boot, "start discarded the changed K sign");
            for elapsed in [0, 1, u64::MAX] {
                assert_eq!(clock.wall_at(elapsed), low.wrapping_add(elapsed) ^ 32,
                           "wall_at discarded the changed K result");
            }
        }
        assert_eq!(stamp_ns(2, 7), 2_000_000_007 ^ 16, "stamp discarded the K word");
        for (sec, ns, other_sec, other_ns) in [(18446744074, 0, 18446744073, 709551616),
                                                (18446744073, 709551616, 18446744074, 0)] {
            assert_eq!(super::outcome(|| stamp_ns(sec, ns)),
                       super::outcome(|| super::stock_time(other_sec, other_ns)),
                       "stamp discarded the changed overflow status");
        }
        for done in 0..=4 {
            for ok in [false, true] {
                assert_eq!(registration(done, ok), !crate::ash_register(done, ok).unwrap(),
                           "registration discarded the changed K result");
            }
        }
    }
}

fn union(mode: &str) {
    for (a, b) in [
        ([0, 1, 7, u32::MAX], [1, 0, 7, 2]),
        ([3, 42, 1, 2], [1, 40, u32::MAX, 0]),
    ] {
        let expected = stock::Insets(a).union(stock::Insets(b)).0;
        match mode {
            "bypass" => assert_eq!(expected, stock::Insets(a).union(stock::Insets(b)).0),
            "public" => assert_eq!(expected, mixed::Insets(a).union(mixed::Insets(b)).0),
            "changed" => assert_eq!(
                expected.map(|word| !word),
                changed::Insets(a).union(changed::Insets(b)).0,
                "union discarded the changed K result"
            ),
            _ => unreachable!(),
        }
    }
}

macro_rules! raw {
    ($m:ident,$w:expr,$h:expr,$density:expr,$s:expr) => {
        $m::RawViewFacts {
            width_px:$w, height_px:$h, density:f32::from_bits($density),
            status:$m::Insets($s[0]),navigation:$m::Insets($s[1]),
            caption:$m::Insets($s[2]),cutout:$m::Insets($s[3])
        }
    };
}
macro_rules! words {
    ($value:expr) => {
        $value.map(|v| [v.pixels[0],v.pixels[1],v.density.to_bits(),
            v.points[0].to_bits(),v.points[1].to_bits(),v.safe_area[0].to_bits(),
            v.safe_area[1].to_bits(),v.safe_area[2].to_bits(),v.safe_area[3].to_bits()])
    };
}

fn views(mode:&str) {
    let sides=[[1,2,3,4],[8,7,6,5],[8,0,4,2],[9,1,0,5]];
    for (w,h) in [(640,480),(8192,1),(8193,1),(1,0),(0,u32::MAX)] {
        let expected=original_view::valid_extent([w,h]);
        let projection=words!(raw!(stock,w,h,2f32.to_bits(),sides).derive());
        if mode=="changed" {
            assert_eq!(changed::valid_extent([w,h]),!expected,"valid_extent discarded the changed K result");
            let actual=words!(raw!(changed,w,h,2f32.to_bits(),sides).derive());
            let flag=if w==640 {projection.is_some()} else {projection.is_none()};
            let data=projection.unwrap_or_default();
            assert_eq!(actual.is_some(),flag,"derive discarded the changed K flag");
            assert_eq!(actual,flag.then(||std::array::from_fn(|i|data[i]^(1<<i))),
                       "derive discarded the changed K words");
        } else {
            assert_eq!(mixed::valid_extent([w,h]),expected);
            assert_eq!(words!(raw!(mixed,w,h,2f32.to_bits(),sides).derive()),projection);
        }
    }
}

// Compare the actual adapters as well as the direct ABI exercise in generated.rs.
fn generated_views() {
    let mut seed=0x79b3f125u32;
    let mut next=|| {seed^=seed<<13; seed^=seed>>17; seed^=seed<<5;seed};
    let mut count=0;
    for i in 0..1_000_000 {
        let d=[0,0x80000000,0x7f800000,0xff800000,0x7fc00001,1,0x00800000,0x7f7fffff]
            .get(i).copied().unwrap_or_else(&mut next);
        let (w,h)=if i<8 {(640,480)} else if i%32==0 {(next(),next())} else {(next()%9000,next()%9000)};
        let s:[[u32;4];4]=std::array::from_fn(|_|std::array::from_fn(|_|next()));
        let source=raw!(stock,w,h,d,s);
        assert_eq!(words!(source.derive()),words!(raw!(mixed,w,h,d,s).derive()),"projection {i} bits={d:#x} {source:?}");
        assert_eq!(original_view::valid_extent([w,h]),mixed::valid_extent([w,h]),"extent {i} {w} {h}");
        assert_eq!(stock::Insets(s[0]).union(stock::Insets(s[1])).0,mixed::Insets(s[0]).union(mixed::Insets(s[1])).0,"union {i} {s:?}");
        count+=1;
    }
    println!("views {count}");
}

fn clock_debug() {
    let samples = [
        (0, 5), (7, 2), (0, 0), (u64::MAX, u64::MAX),
        (0, u64::MAX), (u64::MAX, 0), (1, 0), (0, 1),
        (0, 1 << 63), (1 << 63, 0), (0, (1 << 63) + 1), ((1 << 63) + 1, 0),
    ];
    let expected = samples.map(|pair| stock::LaunchClock::start(|| pair));
    let actual = samples.map(|pair| mixed::LaunchClock::start(|| pair));
    assert_eq!(actual.map(|v| format!("{v:?}")), expected.map(|v| format!("{v:?}")));
    for (reference, clock) in expected.into_iter().zip(actual) {
        assert_eq!(format!("{clock:#?}"), format!("{reference:#?}"));
        assert_eq!(format!("{clock:x?}"), format!("{reference:x?}"));
        assert_eq!(format!("{clock:X?}"), format!("{reference:X?}"));
        for boot in [0, 5, u64::MAX] {
            assert_eq!(clock.wall_at(boot), reference.wall_at(boot));
        }
        for (a, b) in expected.into_iter().zip(actual) {
            assert_eq!(reference == a, clock == b);
        }
    }
}

fn outcome(f: impl FnOnce() -> u64 + std::panic::UnwindSafe) -> Result<u64, String> {
    std::panic::catch_unwind(f).map_err(|p| {
        if let Some(text) = p.downcast_ref::<&str>() {
            return (*text).to_owned();
        }
        p.downcast_ref::<String>().expect("non-text clock panic").clone()
    })
}

fn clocks() {
    for (sec, ns) in [(0, 0), (2, 7), (0, u64::MAX), (1, u64::MAX),
                      (18446744073, 709551615), (18446744073, 709551616),
                      (18446744074, 0), (18446744074, 999999999),
                      (u64::MAX, 0), (u64::MAX, u64::MAX)] {
        let expected = outcome(|| stock_time(sec as i64, ns as i64));
        let actual = outcome(|| mixed::time(sec, ns));
        assert_eq!(expected, actual, "seconds={sec} nanos={ns}");
    }
}

fn button(device: i32, down: bool) -> Input {
    Input::PadButton(PadButtonSample {device, button:31, down, at_ns:0})
}
fn scale(n: i32) {
    let mut reference = stock::PadReservations::default();
    let mut pads = mixed::PadReservations::default();
    for device in (0..n).rev() {
        let event = button(device, true);
        assert_eq!(reference.admit(event, usize::MAX), pads.admit(event, usize::MAX));
        assert_eq!(reference.count(), pads.count());
    }
    assert!(reference.devices().eq(pads.devices()));
    assert!(mixed::max_words(&pads) <= 2 + 2 * 256);
    let snapshot = pads.clone();
    for device in (0..n).step_by(2) {
        assert_eq!(reference.remove(device), pads.remove(device));
    }
    assert_eq!(reference.count(), pads.count());
    assert!(reference.devices().eq(pads.devices()));
    assert!(snapshot.devices().eq(0..n));
    assert!(snapshot.count() == 2 * usize::try_from(n).unwrap());
}
fn boundaries() {
    let mut reference = stock::PadReservations::default();
    let mut pads = mixed::PadReservations::default();
    for device in [i32::MAX, 0, 255, 256, 65535, 65536, 16777215, 16777216, -1] {
        let event = button(device,true);
        assert_eq!(reference.admit(event, 3), pads.admit(event, 3));
        assert!(reference.devices().eq(pads.devices()));
    }
    let release = button(0,false);
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let a = catch_unwind(AssertUnwindSafe(||reference.admit(release,usize::MAX)));
    let b = catch_unwind(AssertUnwindSafe(||pads.admit(release,usize::MAX)));
    assert!(a.is_err() && b.is_err());
    assert_eq!(reference.count(), pads.count());
    assert_eq!(reference.admit(release,0),pads.admit(release,0));
    assert_eq!(reference.count(),pads.count());
    let snapshot=pads.clone();
    let expected:Vec<_>=reference.devices().collect();
    for &device in expected.iter().rev() {
        assert_eq!(reference.remove(device),pads.remove(device));
        assert!(reference.devices().eq(pads.devices()));
        assert_eq!(reference.count(),pads.count());
    }
    assert!(snapshot.devices().eq(expected));
    assert_eq!(mixed::max_words(&pads),0);
    assert!(mixed::released(&pads));
    assert!(pads.admit(button(i32::MAX,true),3));
    assert_eq!(pads.devices().collect::<Vec<_>>(),[i32::MAX]);
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    union(&mode);
    if mode!="bypass" {views(&mode);}
    if mode == "changed" {
        std::panic::set_hook(Box::new(|info| {
            if info.payload().is::<String>() { eprintln!("{info}"); }
        }));
        return changed::verify();
    }
    if mode != "public" { return; }
    generated_views();
    assert_eq!(mixed::boottime_ns(),reference_clock::boottime_ns());
    assert_eq!(mixed::monotonic_ns(),reference_clock::monotonic_ns());
    assert_eq!(mixed::LaunchClock::for_activity().stamps(),reference_clock::LaunchClock::for_activity().stamps());
    clock_debug();
    let hook=std::panic::take_hook();
    std::panic::set_hook(Box::new(|info| { if info.payload().is::<String>() { eprintln!("{info}"); } }));
    clocks();
    boundaries();
    std::panic::set_hook(hook);
    for n in [20000, 40000, 80000] {
        scale(n);
        println!("{n}");
    }
}
