// Build the original Android-only module against a property service double.
extern crate self as exact_android_shell;
extern crate self as exact_game_android;
extern crate self as exact_game_host;
extern crate self as exact_gpu_vulkan;
extern crate self as libc;
pub mod android {
    pub type RawJavaVm = ();
    pub unsafe fn register<T>(_: *mut ()) -> i32 {
        0
    }
}
pub struct HostedProduct<T>(T);
pub trait Library {}
#[derive(Clone)]
pub struct Owner;
impl Owner {
    pub fn ptr(&self) -> *mut () {
        unreachable!()
    }
}
pub struct AndroidWindow;
impl AndroidWindow {
    pub unsafe fn from_owned_raw(_: *mut ()) -> Self {
        unreachable!()
    }
}
pub struct Refusal(pub String);
pub trait AudioPull: Send + Sync {
    fn render_interleaved_realtime(&self, out: &mut [f32], rate: u32) -> u32;
}
pub trait MobileAudioStream {
    fn sample_rate_hz(&self) -> u32;
    fn request_start(&mut self) -> Result<(), Refusal>;
    fn request_pause(&mut self) -> Result<(), Refusal>;
    fn request_stop(&mut self) -> Result<(), Refusal>;
    fn is_disconnected(&self) -> bool;
}
thread_local! { static VALUE: std::cell::Cell<[u8;92]>=const {std::cell::Cell::new([0;92])}; }
pub unsafe fn __system_property_get(_: *const i8, dst: *mut i8) {
    std::ptr::copy_nonoverlapping(VALUE.get().as_ptr(), dst.cast(), 92);
}
#[allow(dead_code, unused_imports)]
#[path = "reference/lib.rs"]
mod original;
mod k {
    include!(concat!(env!("PORT"), "/native/port.rs"));
}
include!("mock.rs");
fn main() {
    use std::fmt::Write;
    let mut vectors = String::new();
    let mut state = 123u32;
    let cases: &[&[u8]] = &[
        b"",
        b"+",
        b"0",
        b"1",
        b"9",
        b"34",
        b"+28",
        b"29\0garbage",
        b" 23",
        b"-1",
        b"++2",
        b"2+",
        b"4294967295",
        b"4294967296",
        b"4294967289",
        b"4294967300",
        b"12\xff",
        b":",
        b"/",
        b"000041",
        &[49; 92],
    ];
    for i in 0..1_000_000 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut b = [0u8; 92];
        let s = state.to_string();
        let data = cases.get(i).copied().unwrap_or(s.as_bytes());
        b[..data.len()].copy_from_slice(data);
        if i >= cases.len() && state % 3 != 0 {
            b[i % 12] = (state >> 16) as u8;
        }
        VALUE.set(b);
        let level = original::api_level();
        assert_eq!(k::as_sdk(&b).unwrap(), level, "{b:?}");
        if i < 32 {
            let bytes = b.iter().map(|x| format!("\\x{x:02x}")).collect::<String>();
            writeln!(
                vectors,
                "pub fn test_sdk_{i}() -> bool:\n\treturn as_sdk(b\"{bytes}\")=={level}"
            )
            .unwrap();
        }
    }
    traces(&mut vectors);
    std::fs::write(env!("VECTORS"), vectors).unwrap();
    println!("1000000");
}
