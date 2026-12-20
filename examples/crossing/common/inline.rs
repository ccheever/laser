// @ref LLP 0049.017.014#integrated-results
#[inline(always)]
pub fn scan(bytes: &[u8]) -> (usize, bool) {
    let mut ascii = true;
    for (index, &b) in bytes.iter().enumerate() {
        if b < 32 || b == 34 || b == 92 {
            return (index, ascii);
        }
        ascii &= b < 128;
    }
    (bytes.len(), ascii)
}
