include!(concat!(env!("S"), "/abi/op.rs"));
use exact_operation::CommitReceipt;
fn main() {
    for i in 0..=255u8 {
        let bytes = [i; 32];
        let mut text = [0; 64];
        assert!(ffi::op_to_hex(&bytes, &mut text).unwrap());
        assert_eq!(text, CommitReceipt(bytes).to_hex());
        for candidate in [
            &text[..],
            &text[..63],
            &text.to_ascii_uppercase()[..],
            &[i & 127; 64][..],
        ] {
            let mut dst = [42; 32];
            let expected = CommitReceipt::from_hex(std::str::from_utf8(candidate).unwrap());
            let ok = ffi::op_from_hex(candidate, &mut dst).unwrap();
            assert_eq!(ok.then_some(CommitReceipt(dst)), expected);
            if !ok {
                assert_eq!(dst, [42; 32]);
            }
        }
    }
    println!("hex: 256 encodes + 1024 decodes");
}
