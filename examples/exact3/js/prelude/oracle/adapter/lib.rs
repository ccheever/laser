include!(env!("BINDINGS"));
use exact_js_api::RuntimeFault;
include!(env!("JP_NAMES"));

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
            3 => tokens.resize(tokens.len() * 2, 0),
            4 => report.resize(report.len() * 2, 0),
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
