#![allow(non_snake_case)]
use std::cell::RefCell;
#[derive(Clone)]
struct Settings {
    format: u32,
    colorspace: Option<Box<u32>>,
    framebuffer_only: bool,
    timeout: bool,
}
struct CAMetalLayer(RefCell<Vec<u32>>);
impl CAMetalLayer {
    fn setDevice(&self, _: Option<&u32>) {
        self.0.borrow_mut().push(1637);
    }
    fn setDrawableSize(&self, _: CGSize) {
        self.0.borrow_mut().push(1638);
    }
    fn setPixelFormat(&self, _: u32) {
        self.0.borrow_mut().push(1639);
    }
    fn setColorspace(&self, _: Option<&u32>) {
        self.0.borrow_mut().push(1640);
    }
    fn setFramebufferOnly(&self, _: bool) {
        self.0.borrow_mut().push(1641);
    }
    fn setAllowsNextDrawableTimeout(&self, _: bool) {
        self.0.borrow_mut().push(1642);
    }
    fn setMaximumDrawableCount(&self, _: usize) {
        self.0.borrow_mut().push(1643);
    }
}
struct CGSize;
impl CGSize {
    fn new(_: u32, _: u32) -> Self {
        Self
    }
}
struct Config {
    width: u32,
    height: u32,
}
fn layer_change(_: &str, apply: impl FnOnce(), rollback: impl FnOnce()) {
    apply();
    rollback();
}
include!("writes.rs");
fn main() {
    for view in [false, true] {
        let layer = CAMetalLayer(Default::default());
        configure(&layer, view);
        let ops = layer.0.take();
        assert_eq!(ops.len(), 12);
        for (i, chunk) in ops.chunks(6).enumerate() {
            println!(
                "gm_test_view(view: {view}, restore: {}, a: {}, b: {}, c: {}, d: {}, e: {}, f: {})",
                i == 1,
                chunk[0],
                chunk[1],
                chunk[2],
                chunk[3],
                chunk[4],
                chunk[5]
            );
        }
    }
}
