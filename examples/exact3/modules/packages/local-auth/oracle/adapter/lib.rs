// Only the generated ABI module contains unsafe declarations.
mod k {
    include!(env!("K_BINDINGS"));
}
pub mod native;
#[cfg(test)]
mod tests;
use exact_module_door::{CallContext, CallOrigin};
use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, ReducerState, StepEnv};
use exact_module_schema::*;
use exact_secrets::desktop::{DesktopSecretStore, OsCredentialBackend, SecretStoreError};
use serde::{Deserialize, Serialize};
use serde_json::json;
pub const PACKAGE_ID: &str = "@exact/local-auth";
pub fn schema() -> ModuleSchema {
    let mut bytes = vec![0; k::la_schema(&mut []).unwrap() as usize];
    assert_eq!(k::la_schema(&mut bytes).unwrap() as usize, bytes.len());
    serde_json::from_slice(&bytes).unwrap()
}

// Check the actual ABI extent before requesting memory. This includes
// the expansion and framing bytes used by the K writer.
fn abi_size(parts: &[usize], expansion: u32, extra: u32) -> Option<usize> {
    let bytes = parts.iter().try_fold(0u32, |total, &len| {
        total.checked_add(u32::try_from(len).ok()?)
    })?;
    usize::try_from(bytes.checked_mul(expansion)?.checked_add(extra)?).ok()
}

fn text(tag: u32) -> String {
    let mut b = [0; 128];
    let n = k::la_text(tag, &mut b).unwrap() as usize;
    String::from_utf8(b[..n].to_vec()).unwrap()
}
fn value(tag: u32) -> serde_json::Value {
    serde_json::from_str(&text(tag)).unwrap()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BiometricStrength {
    None,
    /// Android Class 2 / convenience biometry — cannot gate Keystore crypto keys.
    WeakClass2,
    /// Android Class 3 Strong / Apple Secure Enclave Face ID & Touch ID / Windows Hello.
    StrongClass3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EvaluationEnvironment {
    Device,
    Simulator,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalAuthCapabilities {
    pub biometry: BiometricStrength,
    pub device_passcode_set: bool,
    pub can_protect_secrets: bool,
    pub environment: EvaluationEnvironment,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocalAuthError {
    ForegroundRequired,
    UserActivationRequired,
    WeakBiometryRefused,
    UserCancelled,
    BiometryLockedOut,
    SecretUnavailable(String),
    Unavailable(String),
    NotFound,
}

/// Platform biometric prompt evaluator trait (real OS prompt or deterministic test evaluator).
pub trait AuthEvaluator {
    fn capabilities(&self) -> LocalAuthCapabilities;
    fn evaluate_prompt(
        &self,
        reason: &str,
        require_strong_for_secret: bool,
        ctx: &CallContext,
    ) -> Result<(), LocalAuthError>;
}

/// Pairs local biometric authentication with `secret.keep` without host inversion
/// (LLP 1172.008.000 §3.3).
pub struct LocalAuthService<E: AuthEvaluator, B: OsCredentialBackend> {
    evaluator: E,
    secrets: DesktopSecretStore<B>,
}

#[derive(Clone, Default)]
pub struct LocalAuthReducer;
impl LocalAuthCapabilities {
    pub fn evaluate(
        biometry: BiometricStrength,
        device_passcode_set: bool,
        environment: EvaluationEnvironment,
    ) -> Self {
        Self {
            biometry,
            device_passcode_set,
            environment,
            can_protect_secrets: k::la_capable(
                biometry as u32,
                device_passcode_set,
                environment == EvaluationEnvironment::Simulator,
            )
            .unwrap(),
        }
    }
}
fn tag(err: &LocalAuthError) -> u32 {
    use LocalAuthError::*;
    match err {
        ForegroundRequired => 1,
        UserActivationRequired => 2,
        WeakBiometryRefused => 3,
        UserCancelled => 4,
        BiometryLockedOut => 5,
        SecretUnavailable(_) => 6,
        Unavailable(_) => 7,
        NotFound => 8,
    }
}

impl<E: AuthEvaluator, B: OsCredentialBackend> LocalAuthService<E, B> {
    pub fn new(evaluator: E, secrets: DesktopSecretStore<B>) -> Self {
        Self { evaluator, secrets }
    }
    pub fn capabilities(&self) -> LocalAuthCapabilities {
        assert_eq!(
            k::la_service(0, 0, false, false, false, false, 0).unwrap(),
            10
        );
        self.evaluator.capabilities()
    }
    fn drive(
        &self,
        op: u32,
        key: &str,
        data: &str,
        reason: &str,
        ctx: &CallContext,
    ) -> Result<Option<String>, LocalAuthError> {
        use LocalAuthError::*;
        let mut phase = 0;
        let mut capable = false;
        let mut failure = None;
        let mut result = None;
        loop {
            let status = failure.as_ref().map_or(0, tag);
            phase = k::la_service(
                op,
                phase,
                ctx.foreground,
                ctx.user_activation,
                ctx.origin == CallOrigin::UserGesture,
                capable,
                status,
            )
            .unwrap();
            match phase {
                0 => return Ok(result),
                10 => capable = self.evaluator.capabilities().can_protect_secrets,
                11 | 12 => {
                    failure = self
                        .evaluator
                        .evaluate_prompt(reason, phase == 12, ctx)
                        .err()
                }
                13 => {
                    failure = self
                        .secrets
                        .write_secret(key, Some(data))
                        .err()
                        .map(store_error)
                }
                14 => match self.secrets.read_secret(key) {
                    Ok(Some(s)) => result = Some(s),
                    Ok(None) => failure = Some(NotFound),
                    Err(e) => failure = Some(store_error(e)),
                },
                n if n == status => return Err(failure.unwrap()),
                1 => return Err(ForegroundRequired),
                2 => return Err(UserActivationRequired),
                3 => return Err(WeakBiometryRefused),
                _ => unreachable!(),
            }
        }
    }
    pub fn authenticate(&self, reason: &str, ctx: &CallContext) -> Result<(), LocalAuthError> {
        self.drive(1, "", "", reason, ctx).map(drop)
    }
    pub fn protect_secret(
        &self,
        key: &str,
        data: &str,
        reason: &str,
        ctx: &CallContext,
    ) -> Result<(), LocalAuthError> {
        self.drive(2, key, data, reason, ctx).map(drop)
    }
    pub fn unprotect_secret(
        &self,
        key: &str,
        reason: &str,
        ctx: &CallContext,
    ) -> Result<String, LocalAuthError> {
        self.drive(3, key, "", reason, ctx).map(Option::unwrap)
    }
}
fn store_error(e: SecretStoreError) -> LocalAuthError {
    LocalAuthError::SecretUnavailable(e.to_string())
}
fn checked_count(next: u64) -> u64 {
    if cfg!(debug_assertions) && next == 0 {
        panic!("attempt to add with overflow");
    }
    next
}

fn caps_json(input: &str, flag: bool) -> serde_json::Value {
    let mut wire = Vec::new();
    let mut rest = input;
    loop {
        let (part, tail) = split_chunk(rest);
        let start = wire.len();
        wire.resize(start + abi_size(&[part.len()], 6, 64).unwrap(), 0);
        let n = k::la_reply(
            part.as_bytes(),
            flag,
            start == 0,
            tail.is_empty(),
            &mut wire[start..],
        )
        .unwrap();
        assert!(n > 0);
        wire.truncate(start + n as usize);
        if tail.is_empty() {
            return serde_json::from_slice(&wire).unwrap();
        }
        rest = tail;
    }
}

// Bound each ABI transfer independently of the total output size.
fn split_chunk(input: &str) -> (&str, &str) {
    input.split_at(input.floor_char_boundary(65536))
}
impl L1Reducer for LocalAuthReducer {
    fn initial_state(&self) -> ReducerState {
        ReducerState {
            session: value(20),
            durable: value(21),
        }
    }
    fn step(
        &self,
        state: &ReducerState,
        input: &ReducerInput,
        _: &StepEnv,
    ) -> (ReducerState, Vec<ReducerEffect>) {
        let mut next = state.clone();
        let (call, request_id, op) = match input {
            ReducerInput::Call {
                request_id,
                operation,
                ..
            } => (true, *request_id, operation.as_str()),
            _ => (false, 0, ""),
        };
        let reply = match k::la_reduce(call, op.as_bytes()).unwrap() {
            1 => {
                let default = text(11);
                let b = state.durable[text(23)].as_str().unwrap_or(&default);
                caps_json(b, k::la_protects(b.as_bytes()).unwrap())
            }
            2 => {
                let key = text(25);
                next.session[&key] = json!(checked_count(
                    k::la_increment(state.session[&key].as_u64().unwrap_or_default()).unwrap()
                ));
                value(26)
            }
            _ => return (next, vec![]),
        };
        (
            next,
            vec![ReducerEffect::Reply {
                request_id,
                result: Ok(reply),
            }],
        )
    }
}
