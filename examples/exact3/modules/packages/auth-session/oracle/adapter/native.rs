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
    fn resume<T>(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        id: u64,
        phase: u32,
        outcome: Result<T, AuthSessionError>,
    ) -> Result<T, DoorError> {
        let action = k::au_native(
            &mut self.words,
            phase,
            id,
            false,
            outcome.as_ref().err().map_or(0, tag),
        )
        .unwrap();
        match action {
            42..=44 => Ok(outcome.ok().unwrap()),
            n => {
                let code = text(k::au_error(n).unwrap());
                let _ = d.deliver_reply(c, id, &Err(code.clone()));
                Err(DoorError::Custom {
                    code,
                    message: format!("{:?}", outcome.err().unwrap()),
                })
            }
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
        if k::au_native(
            &mut self.words,
            0,
            id,
            matches!(ad, Admission::Queued(_)),
            0,
        )
        .unwrap()
            == 40
        {
            d.cancel_call(c, id);
            return Err(DoorError::Busy { resource: text(22) });
        }
        self.resume(d, c, id, 1, validate_request(req, &self.grants, &ctx))?;
        let launched = self.edge.launch_sheet(id, req, &ctx);
        let cb = self.resume(d, c, id, 2, launched)?;
        self.last = Some(self.resume(
            d,
            c,
            id,
            3,
            verify_callback_redirect(&req.callback_url, &req.state, &cb),
        )?);
        let reply = result(&cb, req.ephemeral);
        d.deliver_reply(c, id, &Ok(reply.clone()))?;
        Ok(reply)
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
