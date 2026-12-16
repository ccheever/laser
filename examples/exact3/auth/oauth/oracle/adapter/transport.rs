use crate::{ffi, AuthError};
use std::borrow::Cow;
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig};
use url::{Position, Url};
pub struct TokenResponse {
    pub(crate) raw: Vec<u8>,
    pub(crate) words: [u64; 10],
}
impl TokenResponse {
    pub fn from_json(body: &[u8]) -> Result<Self, AuthError> {
        let mut words = [0; 10];
        let mut buf = vec![0; body.len().min(32768)];
        if !ffi::oa_token(body, &mut words, &mut buf).unwrap_or(false) {
            return Err(AuthError::InvalidTokenResponse);
        }
        Ok(Self {
            raw: body.to_owned(),
            words,
        })
    }
    pub fn expires_in(&self) -> Option<u64> {
        (self.words[5] != 0).then_some(self.words[4])
    }
    pub fn received_at(mut self, at: Option<Duration>) -> Self {
        let v = at.unwrap_or_default();
        ffi::oa_stamp(
            at.is_some(),
            v.as_secs(),
            v.subsec_nanos().into(),
            &mut self.words[7..],
        )
        .unwrap();
        self
    }
    pub fn refusal(status: u16, body: &[u8]) -> AuthError {
        AuthError::from_tag(ffi::oa_refusal(status.into(), &body[..body.len().min(32769)]).unwrap())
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
    let mut p = [0; 12];
    // Url's authority end is a u32. The following path and query can
    // exceed that limit, so lend them separately without a combined buffer.
    let head = &url[..Position::BeforePath];
    let tail = &url[Position::BeforePath..];
    let mut bytes = [0; 160];
    if !ffi::oa_post_plan(head.as_bytes(), local, &mut p, &mut bytes)
        .map_err(|_| AuthError::TokenTransport)?
    {
        return Err(crate::config::invalid(p[9] as u32));
    }
    for part in tail.as_bytes().chunks(65536) {
        let tag = ffi::oa_post_window(part, local).map_err(|_| AuthError::TokenTransport)?;
        if tag != 1 {
            return Err(crate::config::invalid(tag));
        }
    }
    let fields =
        std::str::from_utf8(&bytes[..p[8] as usize]).map_err(|_| AuthError::TokenTransport)?;
    let (prefix, headers) = fields.split_at(p[5] as usize);
    let endpoint = if prefix.is_empty() {
        Cow::Borrowed(url.as_str())
    } else {
        let mut endpoint = String::new();
        endpoint
            .try_reserve_exact(
                prefix
                    .len()
                    .checked_add(tail.len())
                    .ok_or(AuthError::TokenTransport)?,
            )
            .map_err(|_| AuthError::TokenTransport)?;
        endpoint.push_str(prefix);
        endpoint.push_str(tail);
        Cow::Owned(endpoint)
    };
    let (host, types) = headers.split_at((p[6] - p[5]) as usize);
    let (content_type, accept) = types.split_at((p[7] - p[6]) as usize);
    let tls = TlsConfig::builder()
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    let agent = ureq::Agent::config_builder()
        .proxy(None)
        .max_redirects(p[3] as _)
        .max_redirects_will_error(p[10] != 0)
        .http_status_as_error(p[11] != 0)
        .timeout_global(Some(Duration::from_secs(p[0])))
        .max_response_header_size(p[1] as _)
        .tls_config(tls)
        .build()
        .new_agent();
    let mut req = agent
        .post(endpoint.as_ref())
        .header("Content-Type", content_type)
        .header("Accept", accept);
    if p[4] != 0 {
        req = req.header("Host", host)
    }
    let (sent, status, body) = match req.send(form.as_bytes()) {
        Err(_) => (false, 0, None),
        Ok(mut reply) => (
            true,
            reply.status().as_u16(),
            reply
                .body_mut()
                .with_config()
                .limit(p[2])
                .read_to_vec()
                .ok(),
        ),
    };
    let tag = ffi::oa_http_result(
        sent,
        status.into(),
        body.is_some(),
        body.as_deref().unwrap_or(&[]),
    )
    .unwrap();
    if tag != 0 {
        return Err(AuthError::from_tag(tag));
    }
    TokenResponse::from_json(&body.unwrap())
}
