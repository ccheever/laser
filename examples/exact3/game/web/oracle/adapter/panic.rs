//! One bounded panic receipt for the one session admitted to a wasm instance.
#![allow(unexpected_cfgs)]
#![cfg_attr(panic = "immediate-abort", allow(dead_code, unused_imports))]
use std::fmt::Write;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Mutex,
};

const CAPACITY: usize = 1024;
use crate::k;
struct Receipt {
    bytes: [u8; CAPACITY],
    len: usize,
    cut: bool,
}

#[rustfmt::skip]
impl Receipt {
    const fn new() -> Self { Self { bytes: [0; CAPACITY], len: 0, cut: false } }
    fn reset(&mut self) { self.len = 0; self.cut = false; }
    fn write_refusal(&mut self, refused: &exact_game_core::data::refusal::Refusal) {
        self.reset();
        let encoded=refused.write(|bytes| {
            let n=k::gw_receipt(&mut self.bytes,self.len as u32,1,bytes).unwrap();
            if n==u32::MAX {return Err(())}
            self.len=n as usize;
            Ok(())
        });
        if encoded.is_err() {self.len=k::gw_receipt(&mut self.bytes,0,2,&[]).unwrap() as usize;}
    }
}

impl Write for Receipt {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let state = self.len as u32 | ((self.cut as u32) << 16);
        let n = k::gw_receipt(&mut self.bytes, state, 0, text.as_bytes()).unwrap();
        self.cut = n >> 16 != 0;
        self.len = (n & 65535) as usize;
        Ok(())
    }
}

static TAKEN: AtomicBool = AtomicBool::new(false);
static RECEIPT: Mutex<Receipt> = Mutex::new(Receipt::new());

/// Admits one session for this instance's lifetime; a second needs a new instance.
#[rustfmt::skip]
pub fn claim() -> bool {
    if !k::gw_claim(TAKEN.swap(true, Ordering::Relaxed),cfg!(web_seed_sessions)).unwrap() { return false; }
    // A wasm instance admits exactly one session. Its global hook and fixed
    // receipt therefore belong to that session; no other session can replace it.
    // A panic that aborts at once never reaches a hook, so none is installed.
    #[cfg(not(panic = "immediate-abort"))]
    std::panic::set_hook(Box::new(|info| {
        let mut receipt = RECEIPT.lock().unwrap();
        receipt.reset();
        #[cfg(not(web_seed_drop_payload))]
        if let Some(refused) = info.payload().downcast_ref::<exact_game_core::data::refusal::Refusal>() {
            receipt.write_refusal(refused);
            return;
        }
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        if let Some(text) = info.payload().downcast_ref::<String>().map(String::as_str).or_else(|| info.payload().downcast_ref::<&str>().copied()) {
            let _ = receipt.write_str(text);
        } else { let _ = write!(receipt, "{info}"); }
        #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
        let _ = receipt.write_str("E0001");
    }));
    true
}

/// The abort leaves this fixed buffer alive and immutable for diagnostic reads. Where
/// panics abort at once, it is the refusal raised before the trap.
#[no_mangle]
#[allow(unsafe_code)] // Exported by name to the host; `no_mangle` is an unsafe attribute.
pub extern "C" fn panic_message() -> *const u8 {
    #[cfg(panic = "immediate-abort")]
    return exact_game_core::data::refusal::raised().0;
    #[cfg(not(panic = "immediate-abort"))]
    RECEIPT.lock().unwrap().bytes.as_ptr()
}
#[no_mangle]
#[allow(unsafe_code)] // Exported by name to the host.
pub extern "C" fn panic_len() -> u32 {
    #[cfg(panic = "immediate-abort")]
    return exact_game_core::data::refusal::raised().1 as u32;
    #[cfg(not(panic = "immediate-abort"))]
    (RECEIPT.lock().unwrap().len as u32)
}

#[cfg(test)]
#[path = "../tests/unit/panic.rs"]
mod tests;
