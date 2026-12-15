//! Typed payload, synchronization and pointer boundary for K's receipt.
#![allow(unexpected_cfgs)]
#![cfg_attr(panic = "immediate-abort", allow(dead_code, unused_imports))]
use crate::k;
use exact_game_core::data::refusal::Refusal;
use std::fmt::Write;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};

struct Receipt {
    bytes: [u8; 1024],
    len: usize,
    cut: bool,
}
impl Receipt {
    const fn new() -> Self {
        Self {
            bytes: [0; 1024],
            len: 0,
            cut: false,
        }
    }
    fn send(&mut self, op: u32, chunk: &[u8]) -> Result<(), ()> {
        let state = u32::try_from(self.len).expect("bounded receipt") | ((self.cut as u32) << 16);
        // An oversized typed chunk necessarily overflows the receipt.
        // Present a representable prefix so K chooses the refusal code.
        let chunk = if op == 2 && u32::try_from(chunk.len()).is_err() {
            &chunk[..u32::MAX as usize]
        } else {
            chunk
        };
        let result = k::gw_sink(&mut self.bytes, state, op, chunk).map_err(|_| ())?;
        assert_ne!(result, u32::MAX);
        self.len = (result & 65535) as usize;
        self.cut = result & 65536 != 0;
        if result & 131072 == 0 {
            Ok(())
        } else {
            Err(())
        }
    }
    fn reset(&mut self) {
        self.send(0, &[]).unwrap()
    }
    fn write_refusal(&mut self, r: &Refusal) {
        self.reset();
        let _ = r.write(|chunk| self.send(2, chunk));
    }
}
impl Write for Receipt {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        // Keep the UTF-8 loan representable. Any longer string fills
        // the receipt and K marks it cut during this first loan.
        let end = text.floor_char_boundary(u32::MAX as usize);
        self.send(1, &text.as_bytes()[..end])
            .map_err(|_| std::fmt::Error)
    }
}
static TAKEN: AtomicBool = AtomicBool::new(false);
static RECEIPT: Mutex<Receipt> = Mutex::new(Receipt::new());
fn request(step: u32, taken: bool, typed: bool, text: bool) -> u32 {
    k::gw_hook(
        step,
        taken,
        cfg!(web_seed_sessions),
        cfg!(panic = "immediate-abort"),
        typed,
        cfg!(web_seed_drop_payload),
        cfg!(all(target_arch = "wasm32", not(debug_assertions))),
        text,
    )
    .unwrap()
}

pub fn claim() -> bool {
    let mut step = 0;
    let mut taken = false;
    loop {
        step = request(step, taken, false, false);
        match step {
            0 => return false,
            1 => taken = TAKEN.swap(true, Ordering::Relaxed),
            #[cfg(not(panic = "immediate-abort"))]
            2 => std::panic::set_hook(Box::new(|info| {
                assert_eq!(request(10, false, false, false), 4);
                let mut receipt = RECEIPT.lock().unwrap();
                let typed = info.payload().downcast_ref::<Refusal>();
                #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
                let text = info
                    .payload()
                    .downcast_ref::<String>()
                    .map(String::as_str)
                    .or_else(|| info.payload().downcast_ref::<&str>().copied());
                #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
                let text = None::<&str>;
                receipt.reset();
                match request(11, false, typed.is_some(), text.is_some()) {
                    5 => receipt.write_refusal(typed.unwrap()),
                    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
                    6 => {
                        let _ = receipt.write_str(text.unwrap());
                    }
                    #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
                    7 => {
                        let _ = write!(receipt, "{info}");
                    }
                    8 => receipt.send(8, &[]).unwrap(),
                    _ => unreachable!(),
                }
            })),
            3 => return true,
            _ => unreachable!(),
        }
    }
}
fn read() -> (*const u8, usize) {
    match request(20, false, false, false) {
        4 => {
            let r = RECEIPT.lock().unwrap();
            (r.bytes.as_ptr(), r.len)
        }
        #[cfg(panic = "immediate-abort")]
        9 => exact_game_core::data::refusal::raised(),
        _ => unreachable!(),
    }
}
#[no_mangle]
#[allow(unsafe_code)]
pub extern "C" fn panic_message() -> *const u8 {
    read().0
}
#[no_mangle]
#[allow(unsafe_code)]
pub extern "C" fn panic_len() -> u32 {
    u32::try_from(read().1).unwrap_or(0)
}

#[cfg(test)]
#[path = "../tests/unit/panic.rs"]
mod tests;
