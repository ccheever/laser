// Scratch only. Perturb the completed ABI loan and let the adapter
// consume both the signed length and the bytes as usual.
mod k {
    pub use sw_abi::*;

    pub fn sw_receipt(value: &[u8], dst: &mut [u8]) -> Result<i32, LaserError> {
        let n = sw_abi::sw_receipt(value, dst)?;
        if std::env::var("SW_SKIP").as_deref() == Ok("receipt") && n != 0 {
            dst[0] = if dst[0] == b'0' { b'1' } else { b'0' };
        }
        Ok(n)
    }
}
