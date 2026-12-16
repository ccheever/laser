use crate::{driver, refusal, Result};
use exact_toolchain::digest;
use std::cell::Cell;

struct Head {
    record_sha256: String,
}

struct Signer {
    calls: Cell<u32>,
    fail: bool,
    data: [u8; 8],
}

impl Signer {
    fn record(&self, _: &Head) -> Result<Vec<u8>> {
        self.calls.set(self.calls.get() + 1);
        if self.fail {
            Err(refusal("test.read", "stored record error"))
        } else {
            Ok(self.data.to_vec())
        }
    }
}

include!("reference_reader.rs");

pub fn compare(n: u64, t: u64) -> bool {
    let data = n.to_le_bytes();
    let current = &data[..(t % 9) as usize];
    let signer = Signer { calls: Cell::new(0), fail: t & 128 != 0, data: t.to_be_bytes() };
    let mut want = digest(current);
    match n % 7 {
        0 => want.clear(),
        1 => want.push('0'),
        2 => want.truncate(63),
        3 => want.make_ascii_uppercase(),
        4 => want = digest(&signer.data),
        _ => {}
    }
    let h = Head { record_sha256: want };
    let expected = original(&signer, &h, current).map_err(|e| (e.code, e.reason, e.remedy));
    let calls = signer.calls.replace(0);
    let hash = driver::current_digest(current);
    assert_eq!(hash.as_slice(), digest(current).as_bytes());
    let result = driver::record_of(&h.record_sha256, &hash, current, || signer.record(&h))
        .map_err(|e| (e.code, e.reason, e.remedy));
    assert_eq!(result, expected, "record {n} {t}");
    assert_eq!(signer.calls.get(), calls, "record reads {n} {t}");
    result.is_ok()
}
