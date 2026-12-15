// The K program chooses each borrowed slot and checks every completion.
// The host lends the requested bytes and copies them into the caller's array.
use crate::strings::wasm::{ADVANCE, REQUEST};

const fn transfer<K>(surface: &str, fields: &[(&str, K)], mut out: Option<&mut [u8]>) -> usize {
    let limit = match &out {
        Some(b) => b.len() as u64,
        None => u64::MAX,
    };
    let (mut pc, mut at) = (0, 0);
    loop {
        let bytes = match REQUEST.run([pc, fields.len() as u64, at, limit]) {
            0 => return at as usize,
            1 => MARKER,
            2 => surface.as_bytes(),
            3 => &[0],
            u64::MAX => panic!("record length differs from record_len"),
            i => fields[(i - 4) as usize].0.as_bytes(),
        };
        let end = ADVANCE.run([at, bytes.len() as u64, limit]);
        assert!(end != u64::MAX, "record length differs from record_len");
        if let Some(dst) = &mut out {
            dst.split_at_mut(end as usize)
                .0
                .split_at_mut(at as usize)
                .1
                .copy_from_slice(bytes);
        }
        at = end;
        pc += 1;
    }
}

/// Size of the record in bytes.
pub const fn record_len<K>(surface: &str, fields: &[(&str, K)]) -> usize {
    transfer(surface, fields, None)
}

/// Write the record into an exactly sized array.
pub const fn record<K, const N: usize>(surface: &str, fields: &[(&str, K)]) -> [u8; N] {
    let mut output = [0; N];
    transfer(surface, fields, Some(&mut output));
    output
}
