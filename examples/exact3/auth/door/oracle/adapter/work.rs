use crate::refresh::Resend;
use crate::{headers, AccountDoor, DoorCapability, Unheld};
use exact_auth_oauth::AuthError;
use exact_engine_api::{Engine as _, FailureKind, Reply, Verdict, Work};
use exact_engine_origin::Capability;
use exact_secrets::{LeasedBackend, TypedBackend};
use exact_store_api::StoreDirectory;
use std::{cell::Cell, fmt};

#[derive(Clone)]
pub struct DoorWork {
    pub(crate) capability: DoorCapability,
    pub(crate) work: Work<Capability>,
}

impl DoorWork {
    pub fn capability(&self) -> &DoorCapability {
        &self.capability
    }
    pub fn method(&self) -> &str {
        &self.work.method
    }
    pub fn url(&self) -> &str {
        &self.work.url
    }
    pub fn target(&self) -> &str {
        &self.work.target
    }
    pub fn body(&self) -> &[u8] {
        &self.work.body
    }
    pub fn forced(&self) -> bool {
        self.work.forced
    }
    pub fn header_names(&self) -> impl Iterator<Item = &str> {
        self.work.headers.iter().map(|(name, _)| name.as_str())
    }
}

impl fmt::Debug for DoorWork {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DoorWork")
            .field("capability", &self.capability)
            .field("method", &self.work.method)
            .field("url", &self.work.url)
            .field("target", &self.work.target)
            .field("headers", &self.header_names().collect::<Vec<_>>())
            .field("body", &self.work.body.len())
            .finish()
    }
}

pub struct Outgoing<'a> {
    pub method: &'a str,
    pub url: &'a str,
    pub headers: &'a [(String, String)],
    pub body: &'a [u8],
}

impl fmt::Debug for Outgoing<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names: Vec<_> = self.headers.iter().map(|(name, _)| name).collect();
        f.debug_struct("Outgoing")
            .field("method", &self.method)
            .field("url", &self.url)
            .field("headers", &names)
            .finish()
    }
}

pub(crate) fn scrubbed(kind: FailureKind) -> String {
    let tag = match kind {
        FailureKind::Network => 0,
        FailureKind::Timeout => 1,
        FailureKind::Refused => 2,
        FailureKind::Status => 3,
        FailureKind::Decode => 4,
    };
    let mut text = [0; 64];
    let n = ad_bindings::ad_scrubbed(tag, &mut text).unwrap();
    String::from_utf8(text[..n as usize].to_vec()).unwrap()
}

impl<B: LeasedBackend + 'static, D: StoreDirectory + 'static> AccountDoor<'_, B, D> {
    pub fn take_work(&mut self) -> Vec<DoorWork> {
        self.pump();
        if !ad_bindings::ad_drain(self.stamp.busy, self.work.len().try_into().unwrap()).unwrap() {
            return Vec::new();
        }
        let generation = self.generation();
        crate::door::select_current(std::mem::take(&mut self.work), generation, |item| item.capability.generation)
    }

    pub(crate) fn collect_work(&mut self) {
        let Some(engine) = crate::door::current(&mut self.stage) else {
            return;
        };
        let oauth = engine.sealed_handle(&self.config.auth.access_secret);
        for work in engine.take_work() {
            let mut cursor = [0; 2];
            let count = work.headers.len().try_into().unwrap();
            let handle = oauth.as_deref().unwrap_or_default().as_bytes();
            let mut next =
                ad_bindings::ad_scan(&mut cursor, count, false, &[], &[], oauth.is_some(), handle)
                    .unwrap();
            while next == 1 {
                let (name, value) = &work.headers[cursor[0] as usize];
                next = ad_bindings::ad_scan(
                    &mut cursor,
                    count,
                    true,
                    name.as_bytes(),
                    value.as_bytes(),
                    oauth.is_some(),
                    handle,
                )
                .unwrap();
            }
            assert_eq!(next, 0);
            let mut capability = self.capability(work.capability.clone(), cursor[1] & 1 != 0);
            capability.resend = (cursor[1] & 2 != 0).then(|| Resend::new(work.clone()));
            crate::shared::enqueue(&mut self.work, DoorWork { capability, work });
        }
    }

    pub fn dispatch<R>(
        &mut self,
        work: &DoorWork,
        send: impl FnOnce(&Outgoing<'_>) -> R,
    ) -> Result<R, Verdict> {
        self.follow();
        let resend = work.capability.resend.as_ref();
        match ad_bindings::ad_dispatch(
            self.stamp.busy,
            self.is_live(&work.capability),
            resend.is_some(),
            resend.is_some_and(Resend::cancelled),
        )
        .unwrap()
        {
            0 => return Err(Verdict::StaleGeneration),
            1 => return Err(self.delay(work)),
            2 if !self.admitted(&work.capability) => return Err(Verdict::StaleGeneration),
            2 | 3 => (),
            _ => unreachable!(),
        }
        let oauth = self.config.auth.access_secret.as_str();
        let (grants, controller, backend) = (&self.config.grants, &self.controller, self.backend);
        let (opened, committed) = (self.stamp.opened, &self.committed);
        let Some(engine) = crate::door::current(&mut self.stage) else {
            return Err(Verdict::StaleGeneration);
        };
        let seal = engine.account_seal().unwrap_or_default().to_string();
        let mut table = Vec::new();
        for g in grants {
            table.extend_from_slice(&u32::try_from(g.len()).unwrap().to_le_bytes());
            table.extend_from_slice(g.as_bytes());
        }
        let provider = Cell::new(0);
        let granted = |name: &str| {
            provider
                .set(ad_bindings::ad_reader(&table, name.as_bytes(), oauth.as_bytes()).unwrap());
            provider.get() != 0
        };
        let failure = Cell::new(0);
        let refreshable = controller.refresh().is_some();
        let read = |name: &str| {
            match provider.get() {
                1 => controller.try_read_secret_for_header(name),
                2 => backend.read_typed(name).map_err(AuthError::from),
                _ => unreachable!(),
            }
            .inspect_err(|error| {
                failure.set(
                    ad_bindings::ad_read_error(
                        *error == AuthError::StorageBusy,
                        *error == AuthError::StaleGeneration,
                        *error == AuthError::ExpiredToken,
                        refreshable,
                    )
                    .unwrap(),
                );
            })
        };
        let (turn, resend) = (controller.turn(), work.capability.resend.as_ref());
        let filled = headers::fill(work.work.headers.clone(), &seal, granted, read);
        let action = ad_bindings::ad_filled(
            filled.is_ok(),
            failure.get(),
            resend.is_some(),
            resend.is_some_and(Resend::retry),
        )
        .unwrap();
        match filled {
            Ok(headers) => {
                let (mut send, mut sent) = (Some(send), None);
                let out = Outgoing {
                    method: &work.work.method,
                    url: &work.work.url,
                    headers: &headers,
                    body: &work.work.body,
                };
                if action == 4 {
                    resend.unwrap().sent_at(turn);
                }
                let held = committed.holding(opened, false, &mut || {
                    sent = send.take().map(|send| send(&out));
                });

                match ad_bindings::ad_handoff(
                    held.is_ok(),
                    sent.is_some(),
                    held == Err(Unheld::Busy),
                )
                .unwrap()
                {
                    1 => Ok(sent.unwrap()),
                    2 => Err(self.delay(work)),
                    _ => Err(Verdict::StaleGeneration),
                }
            }
            Err(message) => {
                match action {
                    1 => return Err(self.delay(work)),
                    2 => {
                        return Err(self.park(
                            &work.capability,
                            Reply::Failed {
                                kind: FailureKind::Refused,
                                message,
                            },
                            turn,
                        ))
                    }
                    3 => (),
                    _ => unreachable!(),
                }
                let kind = FailureKind::Refused;
                let verdict =
                    engine.deliver(&work.capability.inner, Reply::Failed { kind, message });
                self.pump();
                Err(verdict)
            }
        }
    }

    fn delay(&mut self, work: &DoorWork) -> Verdict {
        assert_eq!(ad_bindings::ad_observe(&mut self.stamp, 1, 0, false, true).unwrap(), 2);
        crate::shared::enqueue(&mut self.work, work.clone());
        Verdict::Delayed
    }
}
