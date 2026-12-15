use crate::{ffi, AuthError};
#[derive(Clone, Debug)]
pub struct AuthConfig {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub client_id: String,
    pub scopes: Vec<String>,
    pub callback_uri: String,
    pub access_secret: String,
}
pub(crate) fn invalid(tag: u32) -> AuthError {
    use std::sync::OnceLock;
    static HELP: [OnceLock<String>; 10] = [const { OnceLock::new() }; 10];
    AuthError::InvalidConfig(HELP[tag as usize].get_or_init(|| {
        let mut bytes = vec![0; 128];
        let len = ffi::oa_help(tag, &mut bytes).unwrap();
        bytes.truncate(len as usize);
        String::from_utf8(bytes).unwrap()
    }))
}
impl AuthConfig {
    pub fn validate(&self) -> Result<(), AuthError> {
        self.checked().map(drop)
    }
    pub(crate) fn checked(&self) -> Result<([u64; 135], Vec<u8>), AuthError> {
        let mut scopes = Vec::new();
        for s in &self.scopes {
            scopes.extend(
                u32::try_from(s.len())
                    .map_err(|_| invalid(6))?
                    .to_le_bytes(),
            );
            scopes.extend_from_slice(s.as_bytes());
        }
        let mut tmp = vec![
            0;
            scopes.len()
                + 16
                + 9 * (self.issuer.len()
                    + self.authorization_endpoint.len()
                    + self.token_endpoint.len()
                    + self.callback_uri.len())
        ];
        let mut words = [0; 135];
        let mut bank = vec![0; tmp.len() * 3 + self.client_id.len() + self.access_secret.len()];
        let mut endpoint = vec![0; tmp.len() * 2];
        let mut decoded = vec![0; tmp.len()];
        let mut mapped = vec![0; tmp.len() * 2];
        let result = ffi::oa_open(
            self.issuer.as_bytes(),
            self.authorization_endpoint.as_bytes(),
            self.token_endpoint.as_bytes(),
            self.callback_uri.as_bytes(),
            self.client_id.as_bytes(),
            self.access_secret.as_bytes(),
            &scopes,
            &mut tmp,
            &mut decoded,
            &mut mapped,
            &mut endpoint,
            &mut words,
            &mut bank,
        )
        .unwrap();
        if result != 0 {
            return Err(invalid(result));
        }
        bank.truncate(words[0] as usize);
        Ok((words, bank))
    }
}
pub fn callback_scheme(raw: &str) -> Result<String, AuthError> {
    let mut tmp = vec![0; raw.len() * 9 + 16];
    let n = ffi::oa_url(raw.as_bytes(), 3, &mut tmp).unwrap() as usize;
    if n == 0 {
        return Err(invalid(4));
    }
    tmp.truncate(n);
    Ok(String::from_utf8(tmp).unwrap())
}
