//! Raw zero-bindgen WebAssembly FFI bridge (`exact_os_text`) for browser Worker
//! `OffscreenCanvas` 2D text shaping & glyph rasterization (`"WebCanvas2D"`).
//!
//! Each bridge reuses its own packet buffer. Overlapping calls get separate buffers.
//! Host imports write packed little-endian `"EXSL"` / `"EXOG"` packets directly
//! into the caller-owned scratch slice so the host never calls back into WASM
//! allocation during shaping or rasterization.

#[cfg(target_arch = "wasm32")]
use exact_game_host::OsTextBridge;
use std::sync::Mutex;

/// Initial and maximum caller-owned FFI scratch buffer capacity (bytes).
/// Covers up to a full `254 × 254 × 4 + 20 = 258,084` byte RGBA8 emoji glyph packet.
fn initial() -> usize {
    crate::k::got_scratch(false).unwrap() as usize
}
#[cfg(test)]
const MAX_SCRATCH_CAP: usize = 262_144;

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "exact_os_text")]
extern "C" {
    fn shape_line(
        ptr: *const u8,
        len: u32,
        size_px: f32,
        bold: u32,
        out_ptr: *mut u8,
        out_cap: u32,
    ) -> u32;

    fn rasterize_glyph(
        face_index: u32,
        gid: u16,
        size_px: f32,
        out_ptr: *mut u8,
        out_cap: u32,
    ) -> u32;
}

/// Session-owned `OsTextBridge` backed by browser Worker `OffscreenCanvas` 2D
/// (`exact_os_text::{shape_line, rasterize_glyph}`).
pub struct WebOsTextBridge {
    scratch: Mutex<Vec<u8>>,
}

impl Default for WebOsTextBridge {
    fn default() -> Self {
        Self::new()
    }
}

impl WebOsTextBridge {
    /// Creates a new session-scoped Web `OffscreenCanvas` 2D OS text bridge.
    pub fn new() -> Self {
        Self {
            scratch: Mutex::new(vec![0u8; initial()]),
        }
    }

    #[cfg(test)]
    fn call_into_scratch(&self, mut call: impl FnMut(&mut [u8]) -> u32) -> Option<Vec<u8>> {
        self.run(false, &[], |_, buf| call(buf))
    }

    fn run(
        &self,
        raster: bool,
        text: &[u8],
        mut invoke: impl FnMut(u32, &mut [u8]) -> u32,
    ) -> Option<Vec<u8>> {
        let mut state = [0; 4];
        let mut completion = 0;
        let mut loan = None;
        let mut private = Vec::new();
        loop {
            let op = crate::k::got_web(&mut state, raster, text, completion).unwrap();
            match op {
                1 => {
                    loan = self.scratch.try_lock().ok();
                    completion = loan
                        .as_ref()
                        .map_or(0, |v| u32::try_from(v.len()).expect("scratch capacity"));
                }
                2 | 3 | 4 => {
                    let buf = if state[3] == 0 {
                        &mut **loan.as_mut().unwrap()
                    } else {
                        &mut private
                    };
                    if op == 4 {
                        return Some(buf[..state[0] as usize].to_vec());
                    }
                    buf.resize(state[0] as usize, 0);
                    completion = invoke(op, buf);
                }
                5 => return None,
                _ => unreachable!(),
            }
        }
    }

    #[cfg(target_arch = "wasm32")]
    #[allow(unsafe_code)]
    fn request(
        &self,
        raster: bool,
        text: &[u8],
        face: u32,
        gid: u16,
        size: f32,
        bold: bool,
    ) -> Option<Vec<u8>> {
        let len = u32::try_from(text.len()).ok()?;
        self.run(raster, text, |op, buf| {
            let (dst, cap) = (
                buf.as_mut_ptr(),
                u32::try_from(buf.len()).expect("scratch capacity"),
            );
            // SAFETY: The import consumes only the synchronous text and scratch loans.
            unsafe {
                match op {
                    2 => shape_line(text.as_ptr(), len, size, u32::from(bold), dst, cap),
                    3 => rasterize_glyph(face, gid, size, dst, cap),
                    _ => unreachable!(),
                }
            }
        })
    }
}

#[cfg(target_arch = "wasm32")]
impl OsTextBridge for WebOsTextBridge {
    fn shape_line(&self, text: &str, size_px: f32, bold: bool) -> Option<Vec<u8>> {
        self.request(false, text.as_bytes(), 0, 0, size_px, bold)
    }

    fn rasterize_glyph(&self, face_index: u32, gid: u16, size_px: f32) -> Option<Vec<u8>> {
        self.request(true, &[], face_index, gid, size_px, false)
    }
}

#[cfg(test)]
mod tests;
