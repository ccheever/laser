#[test]
fn harvest_read_publication() {
    use crate::k::challenge::{self, Fault::*};
    let mut probes = 0;
    for fault in [Normal, ReadValue, ReadUsed, ReadMessage] {
        challenge::begin(fault);
        let mut r = PlanBytesReader(&[17, 29]);
        let n = r.read_u8().unwrap();
        let remaining = r.0.len();
        let mut bad = PlanBytesReader(&[]);
        let Err(RuntimeFault::BadArguments { detail }) = bad.read_number() else {
            panic!("expected a short field")
        };
        let calls = challenge::end();
        if fault != Normal {
            probes += 1;
        }
        assert_eq!(calls, 12);
        assert_eq!(n, if fault == ReadValue { 18 } else { 17 });
        assert_eq!(remaining, if fault == ReadUsed { 2 } else { 1 });
        assert_eq!(
            detail,
            if fault == ReadMessage {
                "Truncated plan argument bytes"
            } else {
                "truncated plan argument bytes"
            }
        );
    }
    println!("IBX_READER_PUBLICATION {}", probes);
}
