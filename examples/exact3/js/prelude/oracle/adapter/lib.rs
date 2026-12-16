include!(env!("BINDINGS"));
use exact_js_api::RuntimeFault;
include!(env!("JP_NAMES"));

// JA_BAD reserves the last u32 length for the report. Token slots
// have no such sentinel. Saturate before crossing a binding boundary.
pub fn next_capacity(n: usize, ceiling: u32) -> usize {
    n.saturating_mul(2).min(ceiling as usize)
}

pub fn check_forbidden_globals(source: &str) -> Result<(), RuntimeFault> {
    let n = source.len();
    let mut tokens = vec![0; 18 * n.min(4096) + 36];
    let mut cooked = vec![0; n];
    let mut report = vec![0; 128];
    let mut state = [0; 24];
    loop {
        let answer = ffi::jp_check(
            source.as_bytes(),
            &mut tokens,
            &mut cooked,
            &mut report,
            &mut state,
        )
        .unwrap();
        match answer {
            0 => return Ok(()),
            3 => {
                let n = next_capacity(tokens.len(), u32::MAX);
                assert!(n > tokens.len(), "admission token range exhausted");
                tokens.resize(n, 0)
            }
            4 => {
                let n = next_capacity(report.len(), u32::MAX - 1);
                assert!(n > report.len(), "admission report range exhausted");
                report.resize(n, 0)
            }
            _ => {
                let start = (answer >> 32) as usize;
                assert!(start > 0);
                let bytes = &report[start..start + answer as u32 as usize];
                return Err(RuntimeFault::ForbiddenGlobal {
                    name: String::from_utf8(bytes.to_vec()).unwrap(),
                });
            }
        }
    }
}
