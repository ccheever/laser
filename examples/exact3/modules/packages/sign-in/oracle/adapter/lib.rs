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
mod pieces;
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
        let mut table = pieces::Strings::default();
        let [session, durable, data] =
            [&state.session, &state.durable, &payload].map(|v| table.wire(v));
        let estimate = session.len() + durable.len() + data.len();
        let mut dst = vec![0; (1024 + 4 * estimate).min(pieces::MAX)];
        loop {
            let n = si_step(
                tag,
                pieces::bounded(name),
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
                dst.resize(pieces::grow(dst.len(), 0), 0);
                continue;
            }
            let (session, effects) = table.decode(&dst[..n as usize]);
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
    match si_hash_nonce_sha256_hex(pieces::bounded(raw), &mut b).unwrap() {
        0 => Ok(digest(b)),
        3 => Err(SignInError::InvalidNonce),
        _ => unreachable!(),
    }
}
pub fn authorize_request(
    provider: SignInProvider,
    target: Target,
    client_id: &str,
    raw: &str,
    grants: &BTreeSet<String>,
) -> Result<String, SignInError> {
    auth(provider, target, client_id, raw, grants)
}
fn auth(
    provider: SignInProvider,
    target: Target,
    client_id: &str,
    raw: &str,
    grants: &BTreeSet<String>,
) -> Result<String, SignInError> {
    let mut b = [0; 64];
    // Let si_member scan bounded frames. Use a disjoint, single
    // representative for a long client after exact K chunk comparisons.
    let wide = client_id.len() > pieces::PART;
    let client = if wide {
        pieces::validate(client_id);
        b"~".as_slice()
    } else {
        client_id.as_bytes()
    };
    let nonce = pieces::bounded(raw);
    let mut check = |frame: &[u8]| {
        si_authorize_request(provider as u32, target as u32, client, nonce, frame, &mut b).unwrap()
    };
    let mut frame = Vec::new();
    let code = 'scan: {
        for grant in grants {
            let id = if wide {
                if !native::equal_key(grant, client_id) {
                    continue;
                }
                client
            } else {
                if grant.len() > pieces::PART {
                    continue;
                }
                grant.as_bytes()
            };
            if frame.len() + id.len() + 4 > pieces::PART && !frame.is_empty() {
                let code = check(&frame);
                if code != 2 {
                    break 'scan code;
                }
                frame.clear();
            }
            frame.extend((id.len() as u32).to_le_bytes());
            frame.extend(id);
        }
        check(&frame)
    };
    match code {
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
    match si_verify_assertion_nonce(pieces::bounded(raw), pieces::bounded(&v.hashed_nonce)).unwrap()
    {
        0 => Ok(()),
        3 => Err(SignInError::InvalidNonce),
        4 => Err(SignInError::NonceMismatch),
        _ => unreachable!(),
    }
}
