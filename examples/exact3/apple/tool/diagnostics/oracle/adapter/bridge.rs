#[allow(unused_imports, dead_code)]
pub mod diag_k {
    #[link(name = "diag", kind = "static")]
    unsafe extern "C" {}
    include!(env!("DIAG_BINDINGS"));
}

#[doc(hidden)]
pub fn diag_bytes(mode: u32, input: &[u8]) -> Vec<u8> {
    let mut buf = vec![0; input.len()];
    let mut tape = vec![0; 4 * (input.len() + 1)];
    let mut seen = vec![0; input.len() + 4];
    let mut output = vec![0; 1024 + input.len() * 3];
    loop {
        let n = diag_k::at_diagnostics(mode, input, &mut buf, &mut tape, &mut seen, &mut output)
            .unwrap();
        assert_ne!(n, 0, "rejected mode {mode}");
        if n != u32::MAX {
            output.truncate(n as usize);
            return output;
        }
        output.resize(grow(output.len()), 0);
    }
}

pub fn diag_text(mode: u32, a: impl AsRef<str>, b: impl AsRef<str>) -> String {
    let mut w = Loan::tuple(2);
    w.string(a.as_ref());
    w.string(b.as_ref());
    word(&w.call(mode))
}

// A K window never exceeds the u32 binding: growth stops at u32::MAX.
// The callers' inputs are within text_credit, so K fits there.
#[doc(hidden)]
pub fn grow(len: usize) -> usize {
    let limit = u32::MAX as usize;
    assert!(len < limit, "a K window reached the u32 binding");
    len.saturating_mul(2).min(limit)
}

// K's refusal for a diagnostic text or envelope tuple above the reader's
// limit; None when the size fits.
#[doc(hidden)]
pub fn text_credit(size: usize) -> Option<String> {
    let mut message = [0; 96];
    match diag_k::at_text_credit(size as u64, &mut message).unwrap() {
        1 => None,
        n if (2..=96).contains(&n) => Some(String::from_utf8(message[..n as usize].to_vec()).unwrap()),
        _ => panic!("invalid text credit"),
    }
}
