use crate::kernel::*;
use crate::pieces;
include!("storage.rs");

use crate::{
    verify_assertion_nonce, AppleCredentialState, SignInAssertion, SignInError, SignInProvider,
    PACKAGE_ID,
};
use exact_module_door::lease::{Admission, HostCoordinatorRegistry};
use exact_module_door::{CallOrigin, DoorError, ModuleDoor};
use exact_module_schema::Target;
use serde_json::Value as Json;
use std::collections::{BTreeMap, BTreeSet};

pub trait SignInEdge: Send {
    fn present_apple(
        &mut self,
        client_id: &str,
        hashed_nonce: &str,
    ) -> Result<SignInAssertion, SignInError>;
    fn apple_credential_state(&self, user_id: &str) -> AppleCredentialState;
    fn present_google(
        &mut self,
        client_id: &str,
        hashed_nonce: &str,
    ) -> Result<SignInAssertion, SignInError>;
    fn revoke_user(&mut self, user_id: &str);
    fn destroy(&mut self);
    fn is_destroyed(&self) -> bool;
}

#[derive(Default)]
pub struct UnboundSignInEdge {
    state: [u8; 1],
}

fn label(code: u32) -> String {
    let mut buf = [0; 96];
    let n = si_label(code, &mut buf).unwrap();
    String::from_utf8(buf[..n as usize].to_vec()).unwrap()
}
impl SignInEdge for UnboundSignInEdge {
    fn present_apple(&mut self, _: &str, _: &str) -> Result<SignInAssertion, SignInError> {
        let mut dst = [0; 96];
        let n = si_unbound(&mut self.state, 0, &mut dst).unwrap();
        Err(SignInError::Unavailable(
            String::from_utf8(dst[..n as usize].to_vec()).unwrap(),
        ))
    }
    fn present_google(&mut self, _: &str, _: &str) -> Result<SignInAssertion, SignInError> {
        let mut dst = [0; 96];
        let n = si_unbound(&mut self.state, 1, &mut dst).unwrap();
        Err(SignInError::Unavailable(
            String::from_utf8(dst[..n as usize].to_vec()).unwrap(),
        ))
    }
    fn apple_credential_state(&self, _: &str) -> AppleCredentialState {
        [
            AppleCredentialState::Authorized,
            AppleCredentialState::Revoked,
            AppleCredentialState::NotFound,
            AppleCredentialState::Transferred,
        ][si_unbound(&mut self.state.clone(), 2, &mut []).unwrap() as usize]
    }
    fn revoke_user(&mut self, _: &str) {
        si_unbound(&mut self.state, 3, &mut []).unwrap();
    }
    fn destroy(&mut self) {
        si_unbound(&mut self.state, 4, &mut []).unwrap();
    }
    fn is_destroyed(&self) -> bool {
        si_unbound(&mut self.state.clone(), 5, &mut []).unwrap() != 0
    }
}
pub struct SignInNativeHost<E: SignInEdge> {
    edge: E,
    clients: [String; 2],
    grants: [SiGrant; 2],
    users: Revocations,
}
impl<E: SignInEdge> SignInNativeHost<E> {
    pub fn new(
        edge: E,
        a: impl Into<String>,
        g: impl Into<String>,
        grants: BTreeSet<String>,
    ) -> Self {
        let clients: [String; 2] = [a.into(), g.into()];
        let grants = clients.each_ref().map(|c| crate::grant(c, &grants));
        Self {
            edge,
            clients,
            grants,
            users: Revocations::default(),
        }
    }
    pub fn is_destroyed(&self) -> bool {
        self.edge.is_destroyed()
    }
    pub fn revoke_credential(&mut self, user: &str) {
        let mut frame = [0; 3];
        loop {
            match si_host(&mut frame, 3, 0, 0, &[], pieces::bounded(user)).unwrap() {
                11 => self.users.edit(1, user),
                12 => self.edge.revoke_user(user),
                7 => return,
                _ => unreachable!(),
            }
        }
    }
    pub fn sign_in_with_apple(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        activation: bool,
        foreground: bool,
        raw: &str,
    ) -> Result<Json, DoorError> {
        self.call(d, c, owner, activation, foreground, raw, 0)
    }
    pub fn sign_in_with_google(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        activation: bool,
        foreground: bool,
        raw: &str,
    ) -> Result<Json, DoorError> {
        self.call(d, c, owner, activation, foreground, raw, 1)
    }
    pub fn get_apple_credential_state(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        user: &str,
    ) -> Result<Json, DoorError> {
        self.call(d, c, owner, false, true, user, 2)
    }
    fn call(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        active: bool,
        fg: bool,
        arg: &str,
        op: u32,
    ) -> Result<Json, DoorError> {
        let mut params = [0; 5];
        assert!(si_door(op, active, fg, &mut params).unwrap());
        let origin = [CallOrigin::App, CallOrigin::UserGesture][params[2] as usize].clone();
        let mut frame = [0; 3];
        let (mut completion, mut error, mut id) = (0, 0, 0);
        let mut provider_error = None;
        let mut door_error = None;
        let mut value = None;
        loop {
            let (users, key) = if op == 2 {
                self.users.loan(arg)
            } else {
                (&[][..], &[][..])
            };
            let command = si_host(&mut frame, op, completion, error, users, key).unwrap();
            completion = 0;
            match command {
                1 => match d.admit_call(
                    c,
                    PACKAGE_ID,
                    &label(params[0]),
                    &BTreeMap::from([(label(params[1]), Json::String(arg.to_owned()))]),
                    owner,
                    origin.clone(),
                    params[3] != 0,
                    params[4] != 0,
                    false,
                    None,
                    None,
                ) {
                    Ok((ctx, admission)) => {
                        id = ctx.request_id;
                        completion = matches!(admission, Admission::Queued(_)) as u32;
                    }
                    Err(e) => {
                        door_error = Some(e);
                        completion = 2;
                    }
                },
                2 => match self.present(frame[2], d.target, arg) {
                    Ok(v) => value = Some(v),
                    Err(e) => {
                        error = match e {
                            SignInError::ClientIdGrantDenied { .. } => 0,
                            SignInError::NonceMismatch => 1,
                            SignInError::InvalidNonce => 2,
                            SignInError::Unavailable(_) => 3,
                            SignInError::UnsupportedOnTarget(_) => 4,
                        };
                        provider_error = Some(e);
                        completion = 1;
                    }
                },
                3 => {
                    value = Some(Json::String(label(
                        self.edge.apple_credential_state(arg) as u32
                    )))
                }
                4 => {
                    let v = value.get_or_insert_with(|| Json::String(label(1)));
                    if let Err(e) = d.deliver_reply(c, id, &Ok(v.clone())) {
                        door_error = Some(e);
                        completion = 2;
                    }
                }
                5 => {
                    let _ = d.cancel_call(c, id);
                }
                6 => completion = d.deliver_reply(c, id, &Err(label(frame[2]))).is_err() as u32,
                7 => return Ok(value.unwrap()),
                8 => return Err(door_error.unwrap()),
                9 => {
                    return Err(DoorError::Custom {
                        code: label(frame[2]),
                        message: {
                            let e = provider_error.unwrap();
                            let (tag, arg) = match &e {
                                SignInError::ClientIdGrantDenied {
                                    provider,
                                    client_id,
                                } => (*provider as u32, client_id.as_str()),
                                SignInError::UnsupportedOnTarget(t) => (*t as u32, ""),
                                SignInError::Unavailable(s) => (0, s.as_str()),
                                _ => (0, ""),
                            };
                            pieces::render_parts(arg, |part, first, last, dst| {
                                si_error(frame[2], tag, part, first, last, dst).unwrap()
                            })
                        },
                    })
                }
                10 => {
                    return Err(DoorError::Busy {
                        resource: label(frame[2]),
                    })
                }
                _ => unreachable!(),
            }
        }
    }
    fn present(&mut self, action: u32, target: Target, arg: &str) -> Result<Json, SignInError> {
        let provider = [SignInProvider::Apple, SignInProvider::Google][action as usize];
        let client = &self.clients[action as usize];
        let mut digest = String::new();
        let mut assertion = None;
        let mut failure = None;
        let mut command = si_next(action, 0, false).unwrap();
        loop {
            let r = match command {
                1 => crate::auth(provider, target, client, arg, &self.grants[action as usize])
                    .map(|v| digest = v),
                2 => self
                    .edge
                    .present_apple(client, &digest)
                    .map(|v| assertion = Some(v)),
                3 => self
                    .edge
                    .present_google(client, &digest)
                    .map(|v| assertion = Some(v)),
                4 => verify_assertion_nonce(arg, assertion.as_ref().unwrap()),
                5 => {
                    self.users.edit(2, &assertion.as_ref().unwrap().user_id);
                    Ok(())
                }
                6 => break,
                9 => return Err(failure.unwrap()),
                _ => unreachable!(),
            };
            failure = r.err();
            command = si_next(action, command, failure.is_some()).unwrap();
        }
        let a = assertion.unwrap();
        if a.identity_token.len().max(a.user_id.len()) > pieces::PART {
            let mut dst = [0; 128];
            let n = si_assertion(a.provider as u32, b"~", b"^", &mut dst).unwrap();
            let data = pieces::render(
                &dst[..n as usize],
                &[&a.identity_token, &a.user_id],
                Some(base_quote),
            );
            return Ok(serde_json::from_slice(&data).unwrap());
        }
        let [token, user] = [a.identity_token.as_bytes(), a.user_id.as_bytes()];
        let mut dst = vec![0; 128 + 6 * (token.len() + user.len())];
        let n = si_assertion(a.provider as u32, token, user, &mut dst).unwrap();
        Ok(serde_json::from_slice(&dst[..n as usize]).unwrap())
    }
    pub fn destroy(&mut self, d: &mut ModuleDoor, c: &mut HostCoordinatorRegistry) {
        let mut frame = [0; 3];
        loop {
            match si_host(&mut frame, 4, 0, 0, &[], &[]).unwrap() {
                13 => self.users.edit(3, ""),
                14 => self.edge.destroy(),
                15 => {
                    let _ = d.destroy(c);
                }
                7 => return,
                _ => unreachable!(),
            }
        }
    }
    pub fn run_canonical_scenario(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
    ) -> Result<(Json, Json, Json), DoorError> {
        let mut args = [0; 2];
        let (mut a, mut state, mut g) = (Json::Null, Json::Null, Json::Null);
        for step in 0.. {
            let cmd = si_scenario(step, &mut args).unwrap();
            let owner = args[0].into();
            match cmd {
                0 => a = self.sign_in_with_apple(d, c, owner, true, true, &label(args[1]))?,
                1 => g = self.sign_in_with_google(d, c, owner, true, true, &label(args[1]))?,
                2 => {
                    state = self.get_apple_credential_state(
                        d,
                        c,
                        owner,
                        a["userId"].as_str().unwrap_or(&label(args[1])),
                    )?
                }
                3 => {
                    self.destroy(d, c);
                    return Ok((a, state, g));
                }
                _ => unreachable!(),
            }
        }
        unreachable!()
    }
}
