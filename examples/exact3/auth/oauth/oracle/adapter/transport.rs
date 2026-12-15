use crate::{ffi, AuthError};
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig};
use url::Url;
pub struct TokenResponse {
    pub(crate) raw: Vec<u8>,
    lifetime: Option<u64>,
    pub(crate) receipt: Option<Duration>,
}
impl TokenResponse {
    pub fn from_json(body: &[u8]) -> Result<Self, AuthError> {
        let mut words = [0; 7];
        let mut buf = vec![0; body.len().min(32768)];
        if !ffi::oa_token(body, &mut words, &mut buf).unwrap() {
            return Err(AuthError::InvalidTokenResponse);
        }
        Ok(Self {
            raw: body.to_owned(),
            lifetime: (words[5] != 0).then_some(words[4]),
            receipt: None,
        })
    }
    pub fn expires_in(&self) -> Option<u64> {
        self.lifetime
    }
    pub fn received_at(mut self, at: Option<Duration>) -> Self {
        self.receipt = at;
        self
    }
    pub fn refusal(status: u16, body: &[u8]) -> AuthError {
        AuthError::from_tag(ffi::oa_refusal(status.into(), body).unwrap())
    }
}
pub trait TokenTransport {
    fn exchange(&self, endpoint: &Url, form: &str) -> Result<TokenResponse, AuthError>;
}
#[derive(Clone, Copy, Default)]
pub struct LoopbackHttpTransport;
#[derive(Clone, Copy, Default)]
pub struct HttpsTokenTransport;
impl TokenTransport for LoopbackHttpTransport {
    fn exchange(&self, url: &Url, form: &str) -> Result<TokenResponse, AuthError> {
        post(url, form, true)
    }
}
impl TokenTransport for HttpsTokenTransport {
    fn exchange(&self, url: &Url, form: &str) -> Result<TokenResponse, AuthError> {
        post(url, form, false)
    }
}
fn post(url: &Url, form: &str, local: bool) -> Result<TokenResponse, AuthError> {
    let mut p = [0; 5];
    if !ffi::oa_post(url.as_str().as_bytes(), local, &mut p).unwrap() {
        return Err(AuthError::InvalidConfig(if local {
            "Use a loopback HTTP token URL for the fixture."
        } else {
            "Use an HTTPS token URL."
        }));
    }
    let mut endpoint = url.clone();
    if p[4] != 0 {
        endpoint
            .set_host(Some("127.0.0.1"))
            .map_err(|_| AuthError::TokenTransport)?;
    }
    let tls = TlsConfig::builder()
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    let agent = ureq::Agent::config_builder()
        .proxy(None)
        .max_redirects(p[3] as _)
        .max_redirects_will_error(false)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(p[0])))
        .max_response_header_size(p[1] as _)
        .tls_config(tls)
        .build()
        .new_agent();
    let mut req = agent
        .post(endpoint.as_str())
        .header("Content-Type", "application/x-www-form-urlencoded")
        .header("Accept", "application/json");
    if p[4] != 0 {
        req = req.header("Host", url.authority())
    }
    let mut reply = req
        .send(form.as_bytes())
        .map_err(|_| AuthError::TokenTransport)?;
    let status = reply.status().as_u16();
    let body = reply.body_mut().with_config().limit(p[2]).read_to_vec();
    let tag =
        ffi::oa_response(status.into(), body.is_ok(), body.as_deref().unwrap_or(&[])).unwrap();
    if tag != 0 {
        return Err(AuthError::from_tag(tag));
    }
    TokenResponse::from_json(&body.unwrap())
}
