include!(concat!(env!("K_ABI"), "/oauth.rs"));
mod config;
mod error;
mod session;
mod transport;
pub use config::{callback_scheme, AuthConfig};
pub use error::{AuthError, AuthOutcome};
pub use session::*;
pub use transport::*;

pub fn account_key(issuer: &str, subject: &str) -> String {
    // The public API frames each field with its u32 length. Preserve
    // the reference's explicit precondition before any ABI conversion.
    for field in [issuer, subject] {
        u32::try_from(field.len()).expect("account identity must fit in 32 bits");
    }
    let mut dst = [0; 64];
    match ffi::oa_account_key(issuer.as_bytes(), subject.as_bytes(), &mut dst) {
        Ok(true) => std::str::from_utf8(&dst)
            .expect("K returned non-ASCII hex")
            .into(),
        _ => panic!("K rejected a representable UTF-8 identity"),
    }
}
