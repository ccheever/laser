pub mod native;

#[cfg(test)]
mod tests;

use exact_grants::Origin;
use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};
use std::collections::{BTreeMap, BTreeSet};

pub const PACKAGE_ID: &str = "@exact/oauth";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OAuthError {
    InvalidPkce(String),
    UngrantedOrigin(String),
    StateMismatch,
    IssuerMismatch {
        expected: String,
        actual: Option<String>,
    },
    MissingCode,
    TokenExpired {
        exp: i64,
        now: i64,
    },
    InvalidIdToken(String),
    NoRefreshToken,
    AuthEpochStale,
    SessionChanged,
    SignedOut,
    Unavailable(String),
    RevocationRequiredBeforeLogout,
    RevocationFailed(String),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub issuer: String,
    pub authorization_endpoint: String,
    pub token_endpoint: String,
    pub revocation_endpoint: Option<String>,
    pub end_session_endpoint: Option<String>,
    pub client_id: String,
    pub redirect_uri: String,
    pub require_rfc9207_iss: bool,
    pub allow_lan_dev_http: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenSet {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub id_token: Option<String>,
    pub expires_at_secs: i64,
    pub rotation_epoch: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingAuthorization {
    pub state: String,
    pub code_verifier: String,
    pub code_challenge: String,
    pub nonce: Option<String>,
    pub authorize_url: String,
}
#[derive(Clone, Default)]
pub struct OAuthReducer;
mod k;
mod store;
use store::{Table, bytes};
fn call(mut f: impl FnMut(&mut [u8]) -> i64) -> Result<Vec<u8>, i64> {
    let mut dst = vec![0; 256];
    loop {
        match f(&mut dst) {
            -1 => dst.resize(crate::store::grow(dst.len()), 0),
            n if n < 0 => return Err(n),
            n => {
                dst.truncate(usize::try_from(n).unwrap());
                return Ok(dst);
            }
        }
    }
}
fn text(data: Vec<u8>) -> String {
    String::from_utf8(data).unwrap()
}
fn field(data: &mut Vec<u8>, s: &str) {
    data.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    data.extend(s.as_bytes());
}
pub fn base64url_encode(input: &[u8]) -> String {
    text(bytes(|d| k::oa_base64url_encode(input, d).unwrap()))
}
pub fn base64url_decode(input: &str) -> Result<Vec<u8>, OAuthError> {
    call(|d| k::oa_base64url_decode(input.as_bytes(), d).unwrap())
        .map_err(|_| OAuthError::InvalidIdToken("invalid base64url character".into()))
}
pub fn pkce_s256_challenge(verifier: &str) -> Result<String, OAuthError> {
    call(|d| k::oa_pkce_s256_challenge(verifier.as_bytes(), d).unwrap())
        .map(text)
        .map_err(|_| {
            OAuthError::InvalidPkce(
                "PKCE verifier must be 43..=128 RFC 7636 unreserved ASCII chars".into(),
            )
        })
}
pub fn validate_endpoint_origin(
    url: &str,
    grants: &BTreeSet<Origin>,
    lan: bool,
) -> Result<Origin, OAuthError> {
    let mut v = vec![];
    for g in grants {
        field(&mut v, &g.scheme);
        field(&mut v, &g.host);
        field(&mut v, &g.port.to_string());
    }
    match k::oa_validate_endpoint_origin(url.as_bytes(), &v, lan).unwrap() {
        -2 => Err(OAuthError::UngrantedOrigin(format!(
            "scheme {} refused for {url}",
            url.split("://").next().unwrap().to_ascii_lowercase()
        ))),
        n if n < 0 => Err(OAuthError::UngrantedOrigin(url.into())),
        n => Ok(grants
            .iter()
            .nth(usize::try_from(n).unwrap())
            .unwrap()
            .clone()),
    }
}
pub fn validate_id_token_claims(
    token: &str,
    issuer: &str,
    client: &str,
    nonce: Option<&str>,
    now: i64,
    leeway: i64,
) -> Result<Json, OAuthError> {
    let data = call(|d| k::oa_payload(token.as_bytes(), d).unwrap()).map_err(|code| {
        OAuthError::InvalidIdToken(if code == -3 {
            "ID token must be a three-segment compact JWS".into()
        } else {
            "invalid base64url character".into()
        })
    })?;
    let result = k::oa_claims(
        &data,
        issuer.as_bytes(),
        client.as_bytes(),
        nonce.unwrap_or_default().as_bytes(),
        nonce.is_some(),
        now,
        leeway,
    )
    .unwrap();
    let mut expiry = [0];
    let mut detail = |dst: &mut [u8]| k::oa_claim_detail(&data, result, &mut expiry, dst).unwrap();
    Err(match result {
        0 | 1 => {
            let claims = serde_json::from_slice(&data)
                .map_err(|e| OAuthError::InvalidIdToken(e.to_string()))?;
            if result == 0 {
                return Ok(claims);
            }
            OAuthError::InvalidIdToken("invalid JSON payload".into())
        }
        2 => OAuthError::IssuerMismatch {
            expected: issuer.into(),
            actual: call(detail).ok().map(text),
        },
        3 => OAuthError::InvalidIdToken("aud mismatch".into()),
        4 => OAuthError::InvalidIdToken("nonce mismatch".into()),
        5 => OAuthError::InvalidIdToken("missing numeric exp claim".into()),
        6 => OAuthError::TokenExpired {
            exp: {
                assert_eq!(detail(&mut []), 0);
                i64::from_ne_bytes(expiry[0].to_ne_bytes())
            },
            now,
        },
        _ => OAuthError::InvalidIdToken("invalid JSON payload".into()),
    })
}
fn query(
    logout: bool,
    ep: &str,
    client: &str,
    redirect: &str,
    state: &str,
    challenge: &str,
    opt: Option<&str>,
    params: &BTreeMap<String, String>,
) -> Result<String, OAuthError> {
    let mut data = vec![];
    for (key, value) in params {
        field(&mut data, key);
        field(&mut data, value)
    }
    call(|d| {
        k::oa_query(
            logout,
            ep.as_bytes(),
            client.as_bytes(),
            redirect.as_bytes(),
            state.as_bytes(),
            challenge.as_bytes(),
            opt.unwrap_or_default().as_bytes(),
            opt.is_some(),
            &data,
            d,
        )
        .unwrap()
    })
    .map(text)
    .map_err(|n| {
        let key = params.keys().nth(usize::try_from(-3 - n).unwrap()).unwrap();
        OAuthError::InvalidPkce(format!(
            "extra_params may not override reserved OAuth parameter `{key}`"
        ))
    })
}
pub struct OAuthClient {
    config: ProviderConfig,
    pending: Table,
    words: [u64; 3],
    projection: Option<TokenSet>,
}
impl OAuthClient {
    pub fn new(config: ProviderConfig) -> Self {
        Self {
            config,
            pending: Default::default(),
            words: [0; 3],
            projection: None,
        }
    }
    pub fn begin_authorize(
        &mut self,
        state: &str,
        verifier: &str,
        nonce: Option<&str>,
        params: &BTreeMap<String, String>,
        grants: &BTreeSet<Origin>,
    ) -> Result<PendingAuthorization, OAuthError> {
        let c = &self.config;
        validate_endpoint_origin(&c.authorization_endpoint, grants, c.allow_lan_dev_http)?;
        let challenge = pkce_s256_challenge(verifier)?;
        let url = query(
            false,
            &c.authorization_endpoint,
            &c.client_id,
            &c.redirect_uri,
            state,
            &challenge,
            nonce,
            params,
        )?;
        let data = bytes(|d| {
            k::oa_pending(
                state.as_bytes(),
                verifier.as_bytes(),
                challenge.as_bytes(),
                url.as_bytes(),
                nonce.unwrap_or_default().as_bytes(),
                nonce.is_some(),
                d,
            )
            .unwrap()
        });
        self.pending.edit(0, state.as_bytes(), &data);
        Ok(Self::pending_value(&data))
    }
    fn pending_value(data: &[u8]) -> PendingAuthorization {
        let mut fields = store::fields(data).map(|f| std::str::from_utf8(f).unwrap().to_owned());
        PendingAuthorization {
            state: fields.next().unwrap(),
            code_verifier: fields.next().unwrap(),
            code_challenge: fields.next().unwrap(),
            authorize_url: fields.next().unwrap(),
            nonce: fields.next(),
        }
    }
    pub fn verify_callback(
        &mut self,
        params: &BTreeMap<String, String>,
    ) -> Result<(String, PendingAuthorization), OAuthError> {
        let iss = params.get("iss");
        let code = params.get("code").map(String::as_str).unwrap_or_default();
        let (status, pending) = self.pending.consume(
            params.get("state").map(String::as_str),
            self.config.require_rfc9207_iss,
            &self.config.issuer,
            iss.map(String::as_str),
            code,
        );
        match status {
            1 => Err(OAuthError::StateMismatch),
            2 => Err(OAuthError::IssuerMismatch {
                expected: self.config.issuer.clone(),
                actual: iss.cloned(),
            }),
            3 => Err(OAuthError::MissingCode),
            _ => Ok((code.into(), Self::pending_value(&pending))),
        }
    }
    pub fn store_tokens(
        &mut self,
        tokens: TokenSet,
        nonce: Option<&str>,
        now: i64,
    ) -> Result<&TokenSet, OAuthError> {
        if let Some(id) = &tokens.id_token {
            validate_id_token_claims(
                id,
                &self.config.issuer,
                &self.config.client_id,
                nonce,
                now,
                60,
            )?;
        }
        let flags =
            u32::from(tokens.refresh_token.is_some()) | (u32::from(tokens.id_token.is_some()) << 1);
        let image = bytes(|d| {
            check_epoch(|checked| {
                k::oa_tokens(
                    &mut self.words,
                    tokens.access_token.as_bytes(),
                    tokens
                        .refresh_token
                        .as_deref()
                        .unwrap_or_default()
                        .as_bytes(),
                    tokens.id_token.as_deref().unwrap_or_default().as_bytes(),
                    flags,
                    tokens.expires_at_secs as u64,
                    checked,
                    d,
                )
                .unwrap()
            })
        });
        // Decode the published image once for the public borrowed TokenSet.
        // No second credential image is retained after this call.
        let mut fields =
            store::fields(&image[17..]).map(|v| std::str::from_utf8(v).unwrap().to_owned());
        let refresh_token = match call(|d| k::oa_refresh_token(&image, d).unwrap()) {
            Ok(v) => Some(text(v)),
            Err(-3) => None,
            Err(_) => unreachable!(),
        };
        self.projection = Some(TokenSet {
            access_token: fields.next().unwrap(),
            refresh_token,
            id_token: (image[0] & 2 != 0).then(|| fields.last().unwrap()),
            expires_at_secs: i64::from_le_bytes(image[1..9].try_into().unwrap()),
            rotation_epoch: u64::from_le_bytes(image[9..17].try_into().unwrap()),
        });
        Ok(self.tokens().unwrap())
    }
    pub fn prepare_refresh(
        &self,
        grants: &BTreeSet<Origin>,
    ) -> Result<(String, String), OAuthError> {
        let c = &self.config;
        validate_endpoint_origin(&c.token_endpoint, grants, c.allow_lan_dev_http)?;
        let rt = self.tokens().and_then(|t| t.refresh_token.as_ref());
        if k::oa_client(&mut self.words.clone(), 4, rt.is_some(), false).unwrap() != 0 {
            return Err(OAuthError::NoRefreshToken);
        }
        Ok((c.token_endpoint.clone(), rt.unwrap().clone()))
    }
    pub fn complete_revocation(&mut self, success: bool) -> Result<(), OAuthError> {
        if k::oa_client(&mut self.words, 2, success, false).unwrap() == 1 {
            return Err(OAuthError::RevocationFailed(
                "token revocation did not complete".into(),
            ));
        }
        self.projection = None;
        Ok(())
    }
    pub fn build_logout_url(
        &self,
        redirect: &str,
        hint: Option<&str>,
        state: &str,
        grants: &BTreeSet<Origin>,
    ) -> Result<Option<String>, OAuthError> {
        let c = &self.config;
        match k::oa_client(
            &mut self.words.clone(),
            3,
            c.revocation_endpoint.is_some(),
            c.end_session_endpoint.is_some(),
        )
        .unwrap()
        {
            2 => return Err(OAuthError::RevocationRequiredBeforeLogout),
            3 => return Ok(None),
            _ => {}
        }
        let ep = c.end_session_endpoint.as_ref().unwrap();
        validate_endpoint_origin(ep, grants, c.allow_lan_dev_http)?;
        query(
            true,
            ep,
            &c.client_id,
            redirect,
            state,
            "",
            hint,
            &BTreeMap::new(),
        )
        .map(Some)
    }
    pub fn tokens(&self) -> Option<&TokenSet> {
        self.projection.as_ref()
    }
}
pub fn schema() -> ModuleSchema {
    serde_json::from_slice(&bytes(|d| k::oa_schema(d).unwrap())).unwrap()
}
impl L1Reducer for OAuthReducer {
    fn initial_state(&self) -> ReducerState {
        let mut state: Json = serde_json::from_slice(&bytes(|d| {
            k::oa_reduce(&[], 0, 0, false, true, true, d).unwrap()
        }))
        .unwrap();
        ReducerState {
            session: state[0].take(),
            durable: state[1].take(),
        }
    }
    fn step(
        &self,
        state: &ReducerState,
        input: &ReducerInput,
        env: &StepEnv,
    ) -> (ReducerState, Vec<ReducerEffect>) {
        let mut next = state.clone();
        let ReducerInput::Call {
            request_id,
            operation,
            ..
        } = input
        else {
            return (next, vec![]);
        };
        let data = bytes(|d| {
            check_epoch(|checked| {
                k::oa_reduce(
                    operation.as_bytes(),
                    state.session["epoch"].as_u64().unwrap_or_default(),
                    env.now_ms,
                    state.durable["hasRefresh"].as_bool().unwrap_or_default(),
                    false,
                    checked,
                    d,
                )
                .unwrap()
            })
        });
        if data.is_empty() {
            return (next, vec![]);
        }
        let mut value: Json = serde_json::from_slice(&data).unwrap();
        let result = if let Some(reason) = value.as_str() {
            Err(reason.into())
        } else {
            next.session["epoch"] = value[0].take();
            if value[1] == true {
                next.durable["hasRefresh"] = json!(true)
            }
            Ok(value[2].take())
        };
        (
            next,
            vec![ReducerEffect::Reply {
                request_id: *request_id,
                result,
            }],
        )
    }
}

// No publication on -3. Apply this build's overflow policy, and retry
// in wrapping mode only if Rust permits the overflow.
fn check_epoch(mut encode: impl FnMut(bool) -> i64) -> i64 {
    let size = encode(true);
    if size == -3 {
        let _ = std::hint::black_box(u64::MAX) + 1;
        return encode(false);
    }
    size
}
