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
    let mut dst = vec![0; 64];
    assert!(ffi::oa_account_key(issuer.as_bytes(), subject.as_bytes(), &mut dst).unwrap());
    String::from_utf8(dst).unwrap()
}
