// Compare the public error text for every scalar, including ASCII controls.
// Running through xtc_diagnostic checks formatting as well as classification.
use crate::{xtc, Target};

pub fn compare() {
    let mut checked = 0;
    let mut changes = 0;
    let mut escaped = false;
    for cp in 0..=0x10ffff {
        let Some(ch) = char::from_u32(cp) else { continue };
        let next = cp >= 128 && ch.escape_debug().count() > 1;
        if next != escaped {
            changes += 1;
            escaped = next;
        }
        let mut utf8 = [0; 4];
        let target = ch.encode_utf8(&mut utf8);
        let error = Target::parse(target).err().unwrap();
        let mut dst = [0xab; 64];
        let n = xtc::xtc_diagnostic(90, 0, target.as_bytes(), &[], &[], &[], &mut dst).unwrap();
        assert_eq!(n, error.reason.len() as u64, "length for U+{cp:04X}");
        assert_eq!(&dst[..n as usize], error.reason.as_bytes(), "U+{cp:04X}");
        assert_eq!(dst[n as usize], 0xab, "overrun for U+{cp:04X}");
        checked += 1;
    }
    println!("{{\"scalars\":{checked},\"transitions\":{changes}}}");
}
