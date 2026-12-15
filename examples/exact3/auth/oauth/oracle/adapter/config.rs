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
const HELP: [&str; 8] = [
    "",
    "Use an HTTPS or loopback HTTP URL without credentials or fragments.",
    "Use a valid authorization URL and omit OAuth parameters from its query.",
    "Use a valid token URL and omit OAuth parameters from its query.",
    "Use a custom callback scheme and omit OAuth parameters from its query.",
    "Configure a valid OAuth client ID without control characters.",
    "Configure OAuth scopes without whitespace or control characters.",
    "Use an access secret name matching [a-z0-9._-]{1,64} without a leading period.",
];
impl AuthConfig {
    pub fn validate(&self) -> Result<(), AuthError> {
        self.checked().map(drop)
    }
    pub(crate) fn checked(&self) -> Result<(Vec<u8>, String, String), AuthError> {
        let mut scopes = Vec::new();
        for s in &self.scopes {
            scopes.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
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
        let mut urls = [0; 2];
        let mut endpoint = vec![0; tmp.len() * 2];
        let mut decoded = vec![0; tmp.len()];
        let mut mapped = vec![0; tmp.len() * 2];
        let result = ffi::oa_config(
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
            &mut urls,
        )
        .unwrap() as usize;
        if result < 8 {
            return Err(AuthError::InvalidConfig(HELP[result]));
        }
        tmp.truncate(result - 8);
        let (a, b) = endpoint.split_at(urls[0] as usize);
        Ok((
            tmp,
            String::from_utf8(a.to_vec()).unwrap(),
            String::from_utf8(b[..urls[1] as usize].to_vec()).unwrap(),
        ))
    }
}
pub fn callback_scheme(raw: &str) -> Result<String, AuthError> {
    let mut tmp = vec![0; raw.len() * 9 + 16];
    let n = ffi::oa_url(raw.as_bytes(), 3, &mut tmp).unwrap() as usize;
    if n == 0 {
        return Err(AuthError::InvalidConfig(HELP[4]));
    }
    tmp.truncate(n);
    Ok(String::from_utf8(tmp).unwrap())
}
