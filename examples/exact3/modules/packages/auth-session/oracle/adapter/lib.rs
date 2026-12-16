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
use exact_pkg_local_server::{LocalServerError, LocalServerSession};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::net::SocketAddr;
pub const PACKAGE_ID: &str = "@exact/auth-session";
pub fn schema() -> ModuleSchema {
    let mut bytes = vec![0; k::au_schema(&mut []).unwrap() as usize];
    assert_eq!(k::au_schema(&mut bytes).unwrap() as usize, bytes.len());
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
    let n = k::au_text(tag, &mut b).unwrap() as usize;
    String::from_utf8(b[..n].to_vec()).unwrap()
}
fn value(tag: u32) -> serde_json::Value {
    serde_json::from_str(&text(tag)).unwrap()
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthSessionRequest {
    pub auth_url: String,
    pub callback_url: String,
    pub state: String,
    pub ephemeral: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthSessionResult {
    pub callback_url: String,
    pub code: Option<String>,
    pub state: String,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthSessionError {
    Destroyed,
    Busy,
    GrantDenied(String),
    InvalidUrl(String),
    UserActivationRequired,
    StateMismatch { expected: String, actual: String },
    CallbackMismatch { expected: String, actual: String },
    Cancelled,
    Unavailable(String),
    Loopback(LocalServerError),
}

impl From<LocalServerError> for AuthSessionError {
    fn from(value: LocalServerError) -> Self {
        Self::Loopback(value)
    }
}
fn validation(code: u32, url: &str, cb: &str) -> Result<(), AuthSessionError> {
    use AuthSessionError::*;
    Err(match code {
        0 => return Ok(()),
        5 => UserActivationRequired,
        11..=14 => InvalidUrl(text(code) + url),
        15 => InvalidUrl(text(code)),
        16 => GrantDenied(text(code) + cb),
        _ => unreachable!(),
    })
}
pub fn validate_auth_url(url: &str) -> Result<(), AuthSessionError> {
    validation(k::au_url(url.as_bytes()).unwrap(), url, "")
}
pub fn callback_matches_grant(callback: &str, grant: &str) -> bool {
    k::au_grant(callback.as_bytes(), grant.as_bytes()).unwrap()
}
pub fn validate_request(
    req: &AuthSessionRequest,
    grants: &BTreeSet<String>,
    ctx: &CallContext,
) -> Result<(), AuthSessionError> {
    let mut bytes = vec![];
    let mut ends = vec![];
    for item in grants {
        let end =
            abi_size(&[bytes.len(), item.len()], 1, 0).expect("grant list exceeds K capacity");
        ends.push(u32::try_from(end).unwrap());
        bytes.extend_from_slice(item.as_bytes());
    }
    let status = k::au_request(
        req.auth_url.as_bytes(),
        req.callback_url.as_bytes(),
        req.state.as_bytes(),
        &bytes,
        &ends,
        ctx.user_activation,
        ctx.origin == CallOrigin::UserGesture,
    )
    .unwrap();
    validation(status, &req.auth_url, &req.callback_url)
}
pub fn verify_callback_redirect(
    cb: &str,
    state: &str,
    url: &str,
) -> Result<AuthSessionResult, AuthSessionError> {
    use AuthSessionError::*;
    let mut buf = vec![0; abi_size(&[url.len()], 1, 0).expect("redirect exceeds K capacity")];
    let mut ranges = [0; 7];
    let status = k::au_redirect(
        cb.as_bytes(),
        state.as_bytes(),
        url.as_bytes(),
        &mut vec![0; url.len()],
        &mut buf,
        &mut ranges,
    )
    .unwrap();
    let field = |i: usize| {
        ranges[i + 1]
            .checked_sub(1)
            .map(|end| String::from_utf8(buf[ranges[i] as usize..end as usize].to_vec()).unwrap())
    };
    match status {
        0 => Ok(AuthSessionResult {
            callback_url: url.into(),
            state: field(0).unwrap(),
            code: field(2),
            error: field(4),
        }),
        6 => Err(StateMismatch {
            expected: state.into(),
            actual: field(0).unwrap_or_default(),
        }),
        7 => Err(CallbackMismatch {
            expected: cb.into(),
            actual: url[..ranges[6] as usize].into(),
        }),
        17..=19 => Err(InvalidUrl(text(status))),
        _ => panic!("invalid ABI buffers"),
    }
}

fn loop_url(addr: SocketAddr, path: &str, normalize: bool) -> String {
    let mut dst =
        vec![0; abi_size(&[path.len()], 1, 24).expect("loopback path exceeds K capacity")];
    let n = k::au_loopback(addr.port() as u32, path.as_bytes(), normalize, &mut dst).unwrap();
    dst.truncate(n as usize);
    String::from_utf8(dst).unwrap()
}

type Listener = (LocalServerSession, u64, SocketAddr);
#[derive(Default)]
pub struct AuthSessionCore {
    words: [u64; 6],
    listener: Option<Listener>,
    payload: Option<(String, String)>,
}
impl AuthSessionCore {
    fn event(&mut self, op: u32, id: u64) -> u32 {
        k::au_core(&mut self.words, op, id, false, false, 0).unwrap()
    }
    fn release(&mut self, effect: u32) {
        if effect == 32 {
            self.listener.take().unwrap().0.destroy();
        }
        if effect != 8 {
            self.payload = None
        }
    }
    pub fn begin(
        &mut self,
        id: u64,
        mut req: AuthSessionRequest,
        grants: &BTreeSet<String>,
        ctx: &CallContext,
        path: Option<&str>,
    ) -> Result<(String, Option<SocketAddr>), AuthSessionError> {
        use AuthSessionError::*;
        let mut addr = None;
        match k::au_core(&mut self.words, 0, id, path.is_some(), req.ephemeral, 0).unwrap() {
            1 => return Err(Destroyed),
            2 => return Err(Busy),
            31 => {
                let mut srv = LocalServerSession::default();
                let (handle, a) = srv.bind_loopback(&text(36), 0)?;
                req.callback_url = loop_url(a, path.unwrap(), true);
                self.listener = Some((srv, handle, a));
                addr = Some(a);
            }
            34 => {}
            _ => unreachable!(),
        }
        let check = validate_request(&req, grants, ctx);
        let action = k::au_core(
            &mut self.words,
            1,
            id,
            path.is_some(),
            req.ephemeral,
            check.as_ref().err().map_or(0, native::tag),
        )
        .unwrap();
        if action != 35 {
            self.release(action);
            return Err(check.unwrap_err());
        }
        let cb = req.callback_url;
        self.payload = Some((cb.clone(), req.state));
        Ok((cb, addr))
    }
    pub fn is_ephemeral_active(&self) -> Option<bool> {
        match k::au_core(&mut self.words.clone(), 2, 0, false, false, 0).unwrap() {
            0 => None,
            v => Some(v == 2),
        }
    }
    pub fn complete_redirect(
        &mut self,
        id: u64,
        url: &str,
    ) -> Result<AuthSessionResult, AuthSessionError> {
        let action = self.event(4, id);
        if action == 8 {
            return Err(AuthSessionError::Cancelled);
        }
        let (cb, state) = self.payload.take().unwrap();
        self.release(action);
        verify_callback_redirect(&cb, &state, url)
    }
    pub fn cancel(&mut self, id: u64) -> bool {
        let action = self.event(5, id);
        self.release(action);
        action != 8
    }
    pub fn destroy(&mut self) {
        let action = self.event(6, 0);
        self.release(action);
    }
    pub fn accept_loopback_callback(&mut self) -> Result<AuthSessionResult, AuthSessionError> {
        use AuthSessionError::*;
        match self.event(3, 0) {
            8 => return Err(Cancelled),
            20 => {
                self.payload = None;
                return Err(InvalidUrl(text(20)));
            }
            33 => {}
            _ => unreachable!(),
        }
        let (cb, state) = self.payload.take().unwrap();
        let (mut srv, id, addr) = self.listener.take().unwrap();
        let mut outcome = Err(Cancelled);
        loop {
            let served = srv.serve_one_http(id, |req| {
                let url = loop_url(addr, &req.target, false);
                outcome = verify_callback_redirect(&cb, &state, &url);
                let status = k::au_http(outcome.as_ref().err().map_or(0, native::tag)).unwrap();
                let mut headers = vec![(text(32), text(33))];
                let body = match status {
                    200 => {
                        headers.push((text(34), text(35)));
                        29
                    }
                    404 => 30,
                    400 => 31,
                    _ => unreachable!(),
                };
                (
                    u16::try_from(status).unwrap(),
                    headers,
                    text(body).into_bytes(),
                )
            });
            let io = matches!(served, Err(LocalServerError::Io(_)));
            let action =
                k::au_retry(&mut self.words, io, served.is_err() && !io, outcome.is_ok()).unwrap();
            if let Err(e) = served {
                outcome = Err(Loopback(e))
            }
            if action == 32 {
                srv.destroy();
                return outcome;
            }
        }
    }
}
#[derive(Clone, Default)]
pub struct AuthSessionReducer;
fn result(input: &str, flag: bool) -> serde_json::Value {
    let mut wire = Vec::new();
    let mut rest = input;
    loop {
        let (part, tail) = split_chunk(rest);
        let start = wire.len();
        wire.resize(start + abi_size(&[part.len()], 6, 64).unwrap(), 0);
        let n = k::au_reply(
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
impl L1Reducer for AuthSessionReducer {
    fn initial_state(&self) -> ReducerState {
        ReducerState {
            session: value(27),
            durable: value(28),
        }
    }
    fn step(
        &self,
        state: &ReducerState,
        input: &ReducerInput,
        _: &StepEnv,
    ) -> (ReducerState, Vec<ReducerEffect>) {
        let mut next = state.clone();
        let empty = BTreeMap::new();
        let (kind, op, id, args) = match input {
            ReducerInput::Call {
                operation,
                request_id,
                args,
            } => (1, operation.as_str(), *request_id, args),
            ReducerInput::Cancel { .. } => (2, "", 0, &empty),
            _ => (0, "", 0, &empty),
        };
        let key = text(42);
        let answer =
            match k::au_reduce(kind, op.as_bytes(), !state.session[&key].is_null()).unwrap() {
                1 => {
                    let get = |i| args.get(&text(i)).and_then(|v| v.as_str()).unwrap_or("");
                    let (cb, st) = (get(38), get(39));
                    let mut dst = vec![
                        0;
                        abi_size(&[cb.len(), st.len()], 1, 32)
                            .expect("double exceeds K capacity")
                    ];
                    let n = k::au_double(cb.as_bytes(), st.as_bytes(), &mut dst).unwrap();
                    next.session[key] = serde_json::Value::Null;
                    Ok(result(
                        std::str::from_utf8(&dst[..n as usize]).unwrap(),
                        args.get(&text(40))
                            .and_then(|v| v.as_bool())
                            .unwrap_or_default(),
                    ))
                }
                2 => Err(text(2)),
                3 => {
                    next.session = value(27);
                    return (next, vec![]);
                }
                _ => return (next, vec![]),
            };
        (
            next,
            vec![ReducerEffect::Reply {
                request_id: id,
                result: answer,
            }],
        )
    }
}
