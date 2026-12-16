use crate::{AuthSessionError, AuthSessionRequest, AuthSessionResult, PACKAGE_ID};
use exact_module_door::lease::{Admission, HostCoordinatorRegistry};
use exact_module_door::{CallContext, CallOrigin, DoorError, ModuleDoor};
use serde_json::{json, Value as Json};
use std::collections::{BTreeMap, BTreeSet};

/// Thin host browser-sheet edge injected into `AuthSessionNativeHost`.
/// Platform bridges (`ASWebAuthenticationSession`, Android Auth Tab / Custom Tabs, Web popup)
/// implement the same contract behind `ModuleDoor`.
pub trait AuthSessionEdge: Send {
    fn launch_sheet(
        &mut self,
        request_id: u64,
        req: &AuthSessionRequest,
        ctx: &CallContext,
    ) -> Result<String, AuthSessionError>;
    fn cancel_active(&mut self, request_id: u64);
    fn destroy(&mut self);
    fn is_destroyed(&self) -> bool;
}
use super::{k, result, text, validate_request, verify_callback_redirect};
#[derive(Default)]
pub struct UnboundAuthSessionEdge {
    dead: bool,
}
impl AuthSessionEdge for UnboundAuthSessionEdge {
    fn launch_sheet(
        &mut self,
        _: u64,
        _: &AuthSessionRequest,
        _: &CallContext,
    ) -> Result<String, AuthSessionError> {
        Err(match k::au_edge(self.dead, 2).unwrap() {
            1 => AuthSessionError::Destroyed,
            9 => AuthSessionError::Unavailable(text(21)),
            _ => unreachable!(),
        })
    }
    fn cancel_active(&mut self, _: u64) {
        k::au_edge(self.dead, 3).unwrap();
    }
    fn destroy(&mut self) {
        self.dead = k::au_edge(self.dead, 1).unwrap() != 0
    }
    fn is_destroyed(&self) -> bool {
        k::au_edge(self.dead, 0).unwrap() != 0
    }
}
pub(super) fn tag(e: &AuthSessionError) -> u32 {
    use AuthSessionError::*;
    match e {
        Destroyed => 1,
        Busy => 2,
        GrantDenied(_) => 3,
        InvalidUrl(_) => 4,
        UserActivationRequired => 5,
        StateMismatch { .. } => 6,
        CallbackMismatch { .. } => 7,
        Cancelled => 8,
        Unavailable(_) => 9,
        Loopback(_) => 10,
    }
}
pub(super) fn message(e: &AuthSessionError) -> String {
    use exact_pkg_local_server::LocalServerError as L;
    use AuthSessionError::*;
    let (kind, a, b): (u32, &str, &str) = match e {
        GrantDenied(a) | InvalidUrl(a) | Unavailable(a) => (0, a, ""),
        StateMismatch { expected, actual } | CallbackMismatch { expected, actual } => {
            (0, expected, actual)
        }
        Loopback(l) => match l {
            L::NonLoopbackRefused(a) => (1, a, ""),
            L::InvalidPipeName(a) => (2, a, ""),
            L::InvalidSocketPath(a) => (3, a, ""),
            L::Destroyed => (4, "", ""),
            L::InvalidArgument(a) => (5, a, ""),
            L::Io(a) => (6, a, ""),
        },
        _ => (0, "", ""),
    };
    let mut dst = Vec::new();
    let (mut left, mut right) = (a, b);
    let mut resume_second = false;
    loop {
        let (first, tail) = super::split_chunk(left);
        let (second, rest) = if tail.is_empty() {
            super::split_chunk(right)
        } else {
            ("", right)
        };
        let start = dst.len();
        dst.resize(
            start + super::abi_size(&[first.len(), second.len()], 6, 96).unwrap(),
            0,
        );
        let n = k::au_message(
            tag(e),
            kind,
            first.as_bytes(),
            second.as_bytes(),
            start == 0,
            !tail.is_empty(),
            !rest.is_empty(),
            resume_second,
            &mut dst[start..],
        )
        .unwrap();
        assert!(n > 0);
        dst.truncate(start + n as usize);
        if tail.is_empty() && rest.is_empty() {
            break;
        }
        resume_second = tail.is_empty();
        (left, right) = (tail, rest);
    }
    String::from_utf8(dst).unwrap()
}

// Reify the ranges selected by K for the borrowed Rust accessor.
pub(super) fn project(r: &AuthSessionResult) -> AuthSessionResult {
    let code = r.code.as_deref().unwrap_or_default();
    let error = r.error.as_deref().unwrap_or_default();
    let mut bytes = vec![
        0;
        super::abi_size(
            &[r.callback_url.len(), r.state.len(), code.len(), error.len()],
            1,
            0
        )
        .expect("result exceeds K capacity")
    ];
    let mut ends = [0; 6];
    assert!(k::au_publish(
        r.callback_url.as_bytes(),
        r.state.as_bytes(),
        code.as_bytes(),
        error.as_bytes(),
        r.code.is_some(),
        r.error.is_some(),
        &mut bytes,
        &mut ends
    )
    .unwrap());
    let at = |i: usize| {
        String::from_utf8(
            bytes[if i == 0 { 0 } else { ends[i - 1] as usize }..ends[i] as usize].to_vec(),
        )
        .unwrap()
    };
    AuthSessionResult {
        callback_url: at(0),
        state: at(1),
        code: (ends[4] != 0).then(|| at(2)),
        error: (ends[5] != 0).then(|| at(3)),
    }
}
pub struct AuthSessionNativeHost<E: AuthSessionEdge> {
    edge: E,
    grants: BTreeSet<String>,
    words: [u64; 3],
    last: Option<AuthSessionResult>,
}
impl<E: AuthSessionEdge> AuthSessionNativeHost<E> {
    pub fn new(edge: E, grants: BTreeSet<String>) -> Self {
        Self {
            edge,
            grants,
            words: [0; 3],
            last: None,
        }
    }
    pub fn edge(&self) -> &E {
        &self.edge
    }
    pub fn is_destroyed(&self) -> bool {
        self.edge.is_destroyed()
    }
    pub fn last_result(&self) -> Option<&AuthSessionResult> {
        if self.words[2] == 0 {
            None
        } else {
            self.last.as_ref()
        }
    }
    pub fn open_auth_session(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        a: bool,
        f: bool,
        req: &AuthSessionRequest,
    ) -> Result<Json, DoorError> {
        let args = BTreeMap::from([
            (text(37), json!(req.auth_url)),
            (text(38), json!(req.callback_url)),
            (text(39), json!(req.state)),
            (text(40), json!(req.ephemeral)),
        ]);
        let (ctx, ad) = d.admit_call(
            c,
            PACKAGE_ID,
            &text(23),
            &args,
            owner,
            if a {
                CallOrigin::UserGesture
            } else {
                CallOrigin::App
            },
            a,
            f,
            false,
            None,
            None,
        )?;
        let id = ctx.request_id;
        let mut action = k::au_native(
            &mut self.words,
            0,
            id,
            matches!(ad, Admission::Queued(_)),
            0,
        )
        .unwrap();
        let mut launched = String::new();
        let mut verified = None;
        let mut failure = None;
        loop {
            let (phase, completion) = match action {
                40 => {
                    d.cancel_call(c, id);
                    return Err(DoorError::Busy { resource: text(22) });
                }
                41 => (1, validate_request(req, &self.grants, &ctx)),
                42 => (
                    2,
                    self.edge
                        .launch_sheet(id, req, &ctx)
                        .map(|url| launched = url),
                ),
                43 => (
                    3,
                    verify_callback_redirect(&req.callback_url, &req.state, &launched)
                        .map(|r| verified = Some(r)),
                ),
                44 => {
                    self.last = Some(project(verified.as_ref().unwrap()));
                    let reply = result(&launched, req.ephemeral);
                    d.deliver_reply(c, id, &Ok(reply.clone()))?;
                    return Ok(reply);
                }
                n => {
                    let code = text(k::au_error(n).unwrap());
                    let _ = d.deliver_reply(c, id, &Err(code.clone()));
                    return Err(DoorError::Custom {
                        code,
                        message: message(failure.as_ref().unwrap()),
                    });
                }
            };
            failure = completion.err();
            action = k::au_native(
                &mut self.words,
                phase,
                id,
                false,
                failure.as_ref().map_or(0, tag),
            )
            .unwrap();
        }
    }
    pub fn destroy(&mut self, d: &mut ModuleDoor, c: &mut HostCoordinatorRegistry) {
        if k::au_native(&mut self.words, 4, 0, false, 0).unwrap() == 45 {
            self.edge.cancel_active(self.words[1])
        }
        self.edge.destroy();
        d.destroy(c);
    }
    pub fn run_canonical_scenario(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
    ) -> Result<Json, DoorError> {
        let mut reply = Json::Null;
        for step in 0..2 {
            match k::au_scenario(step).unwrap() {
                42 => {
                    reply = self.open_auth_session(
                        d,
                        c,
                        1,
                        true,
                        true,
                        &AuthSessionRequest {
                            auth_url: text(24),
                            callback_url: text(25),
                            state: text(26),
                            ephemeral: true,
                        },
                    )?
                }
                46 => self.destroy(d, c),
                _ => unreachable!(),
            }
        }
        Ok(reply)
    }
}
