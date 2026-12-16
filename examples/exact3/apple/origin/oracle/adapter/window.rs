// Leave room in every output loan for a three-byte replacement per byte
// and the terminator. The C string as a whole is indexed by the host.
use crate::k;
pub const WINDOW: usize = 64 * 1024;

pub fn encode(mut bytes: &[u8], terminate: bool, limit: usize) -> Vec<u8> {
    assert!((4..=WINDOW).contains(&limit));
    let render = if terminate { k::ao_message } else { k::ao_path };
    let mut result = Vec::new();
    loop {
        let loan = &bytes[..bytes.len().min(limit)];
        let n = k::ao_window(loan, bytes.len() as u64).unwrap() as usize;
        assert!(n <= loan.len() && (n > 0 || bytes.is_empty()));
        let (part, tail) = bytes.split_at(n);
        let needed = render(part, &mut []).unwrap();
        let start = result.len();
        result.resize(start + needed as usize, 0);
        assert_eq!(render(part, &mut result[start..]).unwrap(), needed);
        if tail.is_empty() {
            return result;
        }
        if terminate {
            assert_eq!(result.pop(), Some(0));
        }
        bytes = tail;
    }
}
