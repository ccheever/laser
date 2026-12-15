pub mod native;

#[cfg(test)]
mod tests;

use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

use std::collections::BTreeSet;

pub const PACKAGE_ID: &str = "@exact/sign-in";

pub const GOOGLE_SERVER_CLIENT_ID_KEY: &str = "google.serverClientId";

pub const GOOGLE_IOS_CLIENT_ID_KEY: &str = "google.iosClientId";

pub const OPTIONAL_CONFIG_KEYS: &[(&str, &str)] = &[("google", GOOGLE_IOS_CLIENT_ID_KEY)];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SignInProvider {
    Apple,
    Google,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppleCredentialState {
    Authorized,
    Revoked,
    NotFound,
    Transferred,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignInAssertion {
    pub provider: SignInProvider,
    pub identity_token: String,
    pub authorization_code: Option<String>,
    pub user_id: String,
    pub hashed_nonce: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignInError {
    ClientIdGrantDenied {
        provider: SignInProvider,
        client_id: String,
    },
    NonceMismatch,
    InvalidNonce,
    Unavailable(String),
    UnsupportedOnTarget(Target),
}

mod kernel;
use kernel::*;
pub fn schema() -> ModuleSchema {
    let mut dst = vec![0; 16384];
    let n = si_schema(&mut dst).unwrap();
    serde_json::from_slice(&dst[..n as usize]).unwrap()
}

#[derive(Clone, Default)]
pub struct SignInReducer;
impl L1Reducer for SignInReducer {
    fn initial_state(&self) -> ReducerState {
        let mut dst = [0; 512];
        let n = si_initial(&mut dst).unwrap();
        serde_json::from_slice(&dst[..n as usize]).unwrap()
    }
    fn step(
        &self,
        state: &ReducerState,
        input: &ReducerInput,
        env: &StepEnv,
    ) -> (ReducerState, Vec<ReducerEffect>) {
        let (tag, name, id, payload) = match input {
            ReducerInput::Call {
                operation,
                request_id,
                ..
            } => (1, operation.as_str(), *request_id, serde_json::Value::Null),
            ReducerInput::Stimulus { kind, payload } => (2, kind.as_str(), 0, payload.clone()),
            ReducerInput::StreamTick { stream_name } => {
                (3, stream_name.as_str(), 0, serde_json::Value::Null)
            }
            _ => (0, "", 0, serde_json::Value::Null),
        };
        let [session, durable, data] =
            [&state.session, &state.durable, &payload].map(|v| serde_json::to_vec(v).unwrap());
        let mut dst = vec![0; 1024 + 4 * (session.len() + durable.len() + data.len())];
        loop {
            let n = si_step(
                tag,
                name.as_bytes(),
                id,
                env.now_ms,
                env.target.as_str().as_bytes(),
                &session,
                &durable,
                &data,
                &mut dst,
            )
            .unwrap();
            if n == u32::MAX {
                dst.resize(dst.len() * 2, 0);
                continue;
            }
            // This is the typed projection of K output. A resumed Value can
            // legitimately be nested more deeply than the text parser default.
            let mut decoder = serde_json::Deserializer::from_slice(&dst[..n as usize]);
            decoder.disable_recursion_limit();
            let (session, effects) = Deserialize::deserialize(&mut decoder).unwrap();
            decoder.end().unwrap();
            return (
                ReducerState {
                    session,
                    durable: state.durable.clone(),
                },
                effects,
            );
        }
    }
}
fn digest(b: [u8; 64]) -> String {
    String::from_utf8(b.to_vec()).unwrap()
}
pub fn hash_nonce_sha256_hex(raw: &str) -> Result<String, SignInError> {
    let mut b = [0; 64];
    match si_hash_nonce_sha256_hex(raw.as_bytes(), &mut b).unwrap() {
        0 => Ok(digest(b)),
        3 => Err(SignInError::InvalidNonce),
        _ => unreachable!(),
    }
}
fn frames(grants: &BTreeSet<String>) -> Vec<u8> {
    let mut bytes = Vec::new();
    for g in grants {
        bytes.extend(u32::try_from(g.len()).unwrap().to_le_bytes());
        bytes.extend(g.as_bytes())
    }
    bytes
}
pub fn authorize_request(
    provider: SignInProvider,
    target: Target,
    client_id: &str,
    raw: &str,
    grants: &BTreeSet<String>,
) -> Result<String, SignInError> {
    auth(provider, target, client_id, raw, &frames(grants))
}
fn auth(
    provider: SignInProvider,
    target: Target,
    client_id: &str,
    raw: &str,
    grants: &[u8],
) -> Result<String, SignInError> {
    let mut b = [0; 64];
    match si_authorize_request(
        provider as u32,
        target as u32,
        client_id.as_bytes(),
        raw.as_bytes(),
        grants,
        &mut b,
    )
    .unwrap()
    {
        0 => Ok(digest(b)),
        1 => Err(SignInError::UnsupportedOnTarget(target)),
        2 => Err(SignInError::ClientIdGrantDenied {
            provider,
            client_id: client_id.into(),
        }),
        3 => Err(SignInError::InvalidNonce),
        _ => unreachable!(),
    }
}
pub fn verify_assertion_nonce(raw: &str, v: &SignInAssertion) -> Result<(), SignInError> {
    match si_verify_assertion_nonce(raw.as_bytes(), v.hashed_nonce.as_bytes()).unwrap() {
        0 => Ok(()),
        3 => Err(SignInError::InvalidNonce),
        4 => Err(SignInError::NonceMismatch),
        _ => unreachable!(),
    }
}
