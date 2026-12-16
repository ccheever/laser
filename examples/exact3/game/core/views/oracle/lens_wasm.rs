#![allow(dead_code)]
#[derive(Clone, Copy)]
struct Vec2 { x: f32, y: f32 }
#[derive(Clone, Copy)]
enum Lens {
    Orthographic { height: f32, shift: Vec2 },
    Perspective { fov_y: f32, near: f32, shift: Vec2 },
}
impl Lens {
// VALIDATOR
}
#[link(wasm_import_module = "env")]
extern "C" {
    fn message(ptr: *const u8, len: usize);
    fn reason(p: u32, v: f32, near: f32, x: f32, y: f32) -> u32;
}
mod kv {
    pub fn gc_views_lens(p: bool, v: f32, near: f32, x: f32, y: f32) -> Result<u32, ()> {
        Ok(unsafe { super::reason(p as u32, v, near, x, y) })
    }
}
#[no_mangle]
pub fn check(p: u32, value: f32, near: f32, x: f32, y: f32) {
    std::panic::set_hook(Box::new(|info| {
        let text = info.payload_as_str().unwrap_or("");
        unsafe { message(text.as_ptr(), text.len()) }
    }));
    let shift = Vec2 { x, y };
    let lens = if p == 0 { Lens::Orthographic { height: value, shift } }
               else { Lens::Perspective { fov_y: value, near, shift } };
    lens.validate()
}
