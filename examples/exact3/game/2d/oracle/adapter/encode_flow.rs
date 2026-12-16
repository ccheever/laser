#![allow(dead_code)]
#[path = "encode_abi.rs"]
mod g2;
#[path = "live_encode.rs"]
mod live;
#[path = "rust_encode.rs"]
mod reference;

#[derive(Clone, Copy, PartialEq)]
enum Blend {
    Opaque,
    Alpha,
    Add,
}
#[derive(Clone, Copy)]
enum Order {
    Y,
    Key(i32),
}
mod refusal {
    pub fn alpha(name: &'static str) -> ! {
        panic!("{name}")
    }
}
use std::cell::Cell;
thread_local! {
    static INJECT: Cell<Option<usize>> = const { Cell::new(None) };
    static CALL: Cell<Option<&'static str>> = const { Cell::new(None) };
}
fn called(name: &'static str) -> bool {
    assert!(CALL.replace(Some(name)).is_none(), "unexpected second call");
    INJECT.get().is_some()
}
fn index() -> usize {
    INJECT.get().unwrap()
}
fn observed<T>(name: &str, slot: Option<usize>, call: impl FnOnce() -> T) -> T {
    INJECT.set(slot);
    let value = call();
    assert_eq!(CALL.take(), Some(name));
    INJECT.set(None);
    value
}
// F1. Using K in a comparison can preserve call counts and local data
// flow even when a fallback silently replaces every differing answer.
fn fallback(rect: [u32; 4], size: [u32; 2], flip: [bool; 2]) -> [f32; 4] {
    let actual = live::uv(rect, size, flip);
    let rust = reference::uv(rect, size, flip);
    if actual.map(f32::to_bits) == rust.map(f32::to_bits) {
        actual
    } else {
        rust
    }
}
fn main() {
    let mut changes = 0;
    let mut rejected = 0;
    for (rect, size) in [
        ([1, 2, 3, 4], [11, 13]),
        ([0, 0, 1, 1], [1, 1]),
        ([(1 << 24) + 1, 65535, 7, 9], [u32::MAX, 1 << 24]),
    ] {
        for mask in 0..4 {
            let flip = [mask & 1 != 0, mask & 2 != 0];
            let rust = reference::uv(rect, size, flip).map(f32::to_bits);
            for slot in [None, Some(0), Some(1), Some(2), Some(3)] {
                let mut expected = rust;
                if let Some(i) = slot {
                    expected[i] ^= 1;
                }
                let result =
                    observed("g2_uv", slot, || live::uv(rect, size, flip)).map(f32::to_bits);
                if result != expected {
                    eprintln!(
                        "uv did not propagate g2_uv at {rect:?}, flip={flip:?}, slot={slot:?}"
                    );
                    std::process::exit(1);
                }
                let bad = observed("g2_uv", slot, || fallback(rect, size, flip)).map(f32::to_bits);
                assert_eq!(bad, rust);
                if slot.is_some() {
                    changes += 1;
                    assert_ne!(bad, expected);
                    rejected += 1;
                }
            }
        }
    }
    let a = [0.0, -0.0, f32::from_bits(0x7fc12345), 1.25];
    let b = [-9.0, 3.0, 0.125, f32::INFINITY];
    let c = [f32::MIN_POSITIVE, f32::from_bits(1)];
    let payload = reference::encode_payload(a, b, c, 73, u32::MAX);
    let mut bytes = 0;
    for slot in std::iter::once(None).chain((0..payload.len()).map(Some)) {
        let mut expected = payload;
        if let Some(i) = slot {
            expected[i] ^= 1;
            bytes += 1;
        }
        let got = observed("g2_encode_payload", slot, || {
            live::encode_payload(a, b, c, 73, u32::MAX)
        });
        assert_eq!(got, expected, "encode_payload slot {slot:?}");
    }
    let mut bits = 0;
    for slot in std::iter::once(None).chain((0..32).map(Some)) {
        let mut expected = reference::pack_word1(13, Blend::Alpha, Order::Y, 127, -2);
        if let Some(i) = slot {
            expected ^= 1 << i;
            bits += 1;
        }
        let got = observed("g2_word", slot, || {
            live::pack_word1(13, Blend::Alpha, Order::Y, 127, -2)
        });
        assert_eq!(got, expected, "pack_word1 bit {slot:?}");
    }
    std::panic::set_hook(Box::new(|_| {}));
    let mut alpha = 0;
    for (blend, value) in [(Blend::Opaque, 254), (Blend::Opaque, 255), (Blend::Add, 0)] {
        let accepts = |f: fn(&'static str, Blend, u8)| {
            std::panic::catch_unwind(|| f("sprite", blend, value)).is_ok()
        };
        let expected = accepts(reference::opaque_alpha);
        assert_eq!(
            observed("g2_alpha", None, || accepts(live::opaque_alpha)),
            expected
        );
        assert_ne!(
            observed("g2_alpha", Some(0), || accepts(live::opaque_alpha)),
            expected
        );
        alpha += 1;
    }
    println!("{changes} {rejected} {bytes} {bits} {alpha}");
}
