struct ReleaseHead {
    commit: String,
    id: usize,
}
struct Ledger {
    bytes: Vec<u8>,
    heads: Vec<ReleaseHead>,
}
include!("reference_headlog.rs");
include!("headlog_driver.rs");

pub fn compare(n: u64, t: u64) -> bool {
    let choices = ["a", "ab", "", "β", "c\0d"];
    let len = (n & 7) as usize;
    let mut ledger = Ledger {
        bytes: t.to_le_bytes().to_vec(),
        heads: (0..len).map(|i| ReleaseHead {
            commit: choices[(n.rotate_left(7 * i as u32) % 5) as usize].into(), id: i,
        }).collect(),
    };
    let key = choices[(t % 5) as usize];
    let expected = ledger.recorded(key).map(|r| r.id);
    let actual = ledger.xtc_recorded(key).map(|r| r.id);
    assert_eq!(expected, actual, "lookup {n} {t}");
    let raw = n.to_le_bytes();
    let head = &raw[..(t % 9) as usize];
    let mut stock = Ledger { bytes: ledger.bytes.clone(), heads: vec![] };
    stock.original_extend(head);
    ledger.xtc_extend(head);
    assert_eq!(stock.bytes, ledger.bytes, "appended bytes {n} {t}");
    actual.is_some()
}
