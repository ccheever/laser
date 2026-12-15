use exact_auth_test_idp::{ffi, FaultConfig, IdpConfig, TestIdp};
fn main() -> std::io::Result<()> {
    let mut state = [0; 3];
    let mut account = None;
    for arg in std::env::args().skip(1).map(Some).chain([None]) {
        let text = arg.as_deref().unwrap_or_default().as_bytes();
        let code = ffi::id_arg(&mut state, text, arg.is_none()).unwrap();
        match code {
            0 => continue,
            1 => account = arg,
            2 => break,
            _ => {
                let mut error = vec![0; text.len() + 64];
                let n = ffi::id_diagnostic(code, state[0], text, &mut error).unwrap();
                error.truncate(n as usize);
                return Err(std::io::Error::other(String::from_utf8(error).unwrap()));
            }
        }
    }
    let mask = state[2];
    let faults = FaultConfig {
        wrong_state: mask & 1 != 0,
        wrong_iss: mask & 2 != 0,
        access_denied: mask & 4 != 0,
        http_500_token: mask & 8 != 0,
        malformed_token_json: mask & 16 != 0,
        expired_token: mask & 32 != 0,
        ..Default::default()
    };
    let fixture = TestIdp::listen(
        u16::try_from(state[1]).unwrap(),
        IdpConfig {
            default_account: account,
            faults,
            ..Default::default()
        },
    )?;
    println!("{}", fixture.issuer());
    loop {
        std::thread::park()
    }
}
