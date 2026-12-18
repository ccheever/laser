//! @ref LLP 0049.017.010.001#actual-provider-and-cheaper-alternative
pub const ABSENT: u64 = 1 << 32;

pub const WIDTH: [u8; 256] = {
    let mut widths = [0; 256];
    let mut i = 0;
    while i < 256 {
        widths[i] = include_bytes!("layout.bin")[2 * i] & 15;
        i += 1;
    }
    widths
};

#[inline(always)]
pub fn direct<const BYTE: bool>(code: &[u8], pcs: &mut [u32]) -> u64 {
    let mut saved = ABSENT;
    let mut pc = 0;
    for i in 0..code.len() {
        if pc >= code.len() {
            break;
        }
        let op = code[pc] as usize;
        let width = if BYTE {
            WIDTH[op]
        } else {
            include_bytes!("layout.bin")[2 * op] & 15
        } as usize;
        if width == 0 || width > code.len() - pc || i == pcs.len() {
            return ABSENT;
        }
        pcs[i] = pc as u32;
        saved = pc as u64;
        pc += width;
    }
    saved
}

// The caller only wants the sentinel and the scratch writes.
#[inline(always)]
pub fn limited(code: &[u8], pcs: &mut [u32]) -> u64 {
    let mut pc = 0;
    let mut saved = ABSENT;
    for i in 0..code.len().min(pcs.len()) {
        if pc >= code.len() {
            return saved;
        }
        let width = WIDTH[code[pc] as usize] as usize;
        if width == 0 || width > code.len() - pc {
            return ABSENT;
        }
        pcs[i] = pc as u32;
        saved = pc as u64;
        pc += width;
    }
    if pc == code.len() { saved } else { ABSENT }
}
