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
        output.resize(output.len().checked_mul(2).unwrap(), 0);
    }
}
#[doc(hidden)]
pub fn diag_call<T: serde::de::DeserializeOwned>(mode: u32, input: Vec<u8>) -> T {
    serde_json::from_slice(&diag_bytes(mode, &input)).unwrap()
}

#[doc(hidden)]
pub fn diag_text(mode: u32, a: impl AsRef<str>, b: impl AsRef<str>) -> String {
    diag_call(mode, serde_json::to_vec(&(a.as_ref(), b.as_ref())).unwrap())
}
