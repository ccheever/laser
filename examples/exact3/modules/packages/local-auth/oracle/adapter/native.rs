use super::*;
use exact_module_door::{
    lease::{Admission, HostCoordinatorRegistry},
    DoorError, ModuleDoor,
};
use serde_json::Value as Json;
use std::collections::BTreeMap;
pub trait LocalAuthEdge: AuthEvaluator + Send {
    fn invalidate(&mut self);
    fn is_invalidated(&self) -> bool;
}
#[derive(Default)]
pub struct UnboundLocalAuthEdge {
    invalid: bool,
}
impl AuthEvaluator for UnboundLocalAuthEdge {
    fn capabilities(&self) -> LocalAuthCapabilities {
        LocalAuthCapabilities::evaluate(
            BiometricStrength::None,
            false,
            EvaluationEnvironment::Device,
        )
    }
    fn evaluate_prompt(&self, _: &str, _: bool, _: &CallContext) -> Result<(), LocalAuthError> {
        Err(match k::la_edge(self.invalid, 2).unwrap() {
            4 => LocalAuthError::UserCancelled,
            7 => LocalAuthError::Unavailable(text(12)),
            _ => unreachable!(),
        })
    }
}
impl LocalAuthEdge for UnboundLocalAuthEdge {
    fn invalidate(&mut self) {
        self.invalid = k::la_edge(self.invalid, 1).unwrap() != 0
    }
    fn is_invalidated(&self) -> bool {
        k::la_edge(self.invalid, 0).unwrap() != 0
    }
}
pub struct LocalAuthNativeHost<E: LocalAuthEdge> {
    edge: E,
    count: [u64; 1],
}
impl<E: LocalAuthEdge> LocalAuthNativeHost<E> {
    pub fn new(edge: E) -> Self {
        let mut count = [0];
        k::la_native(&mut count, 0, false, false, &[], 0).unwrap();
        Self { edge, count }
    }
    pub fn is_destroyed(&self) -> bool {
        self.edge.is_invalidated()
    }
    pub fn authenticated_count(&self) -> u64 {
        self.count[0]
    }
    pub fn can_authenticate(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
    ) -> Result<Json, DoorError> {
        self.call(d, c, owner, false, true, None)
    }
    pub fn authenticate(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        a: bool,
        f: bool,
        reason: &str,
    ) -> Result<Json, DoorError> {
        self.call(d, c, owner, a, f, Some(reason))
    }
    fn call(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
        owner: u64,
        a: bool,
        f: bool,
        reason: Option<&str>,
    ) -> Result<Json, DoorError> {
        let args = reason
            .map(|r| BTreeMap::from([(text(15), json!(r))]))
            .unwrap_or_default();
        let (ctx, ad) = d.admit_call(
            c,
            PACKAGE_ID,
            &text(17 + reason.is_some() as u32),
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
        let result = match k::la_native(
            &mut self.count,
            1,
            reason.is_some(),
            matches!(ad, Admission::Queued(_)),
            reason.unwrap_or_default().as_bytes(),
            0,
        )
        .unwrap()
        {
            10 => {
                d.cancel_call(c, id);
                return Err(DoorError::Busy { resource: text(13) });
            }
            11 => {
                let caps = self.edge.capabilities();
                caps_json(&text(9 + caps.biometry as u32), caps.can_protect_secrets)
            }
            13 => {
                d.deliver_reply(c, id, &Err(text(14)))?;
                return Err(DoorError::InvalidArgument {
                    field: text(15),
                    reason: text(16),
                });
            }
            12 => {
                let outcome = self.edge.evaluate_prompt(reason.unwrap(), false, &ctx);
                let code = k::la_native(
                    &mut self.count,
                    2,
                    true,
                    false,
                    &[],
                    outcome.as_ref().err().map_or(0, tag),
                )
                .unwrap();
                if code != 0 {
                    let mut msg = [0; 128];
                    let n = k::la_error(code, &mut msg).unwrap();
                    d.deliver_reply(c, id, &Err(text(code)))?;
                    return Err(DoorError::Custom {
                        code: text(code),
                        message: String::from_utf8(msg[..n as usize].to_vec()).unwrap(),
                    });
                }
                value(26)
            }
            _ => unreachable!(),
        };
        d.deliver_reply(c, id, &Ok(result.clone()))?;
        Ok(result)
    }
    pub fn destroy(&mut self, d: &mut ModuleDoor, c: &mut HostCoordinatorRegistry) {
        if k::la_native(&mut self.count, 3, false, false, &[], 0).unwrap() == 14 {
            self.edge.invalidate();
            d.destroy(c);
        }
    }
    pub fn run_canonical_scenario(
        &mut self,
        d: &mut ModuleDoor,
        c: &mut HostCoordinatorRegistry,
    ) -> Result<(Json, Json), DoorError> {
        let mut pair = (Json::Null, Json::Null);
        for i in 0..3 {
            match k::la_scenario(i).unwrap() {
                11 => pair.0 = self.can_authenticate(d, c, 1)?,
                12 => pair.1 = self.authenticate(d, c, 1, true, true, &text(19))?,
                14 => self.destroy(d, c),
                _ => unreachable!(),
            }
        }
        Ok(pair)
    }
}
