use crate::shared::Logins;
use crate::{AccountDoor, Committed, DoorCapability, Unheld};
use exact_auth_oauth::{AuthError, AuthOutcome, TokenResponse, TokenTransport};
use exact_engine_api::Verdict;
use exact_engine_origin::Capability;
use exact_secrets::LeasedBackend;
use exact_store_api::StoreDirectory;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{cell::RefCell, fmt, rc::Rc, sync::Arc};

#[derive(Clone)]
pub(crate) struct Asks {
    logins: Arc<Logins>,
    committed: Arc<dyn Committed>,
}
use url::Url;

#[derive(Clone, PartialEq)]
pub struct SignInTicket(ad_bindings::AdSignIn);
impl Eq for SignInTicket {}

impl SignInTicket {
    fn door(&self) -> u128 {
        (u128::from(self.0.door.hi) << 64) | u128::from(self.0.door.lo)
    }
}
impl fmt::Debug for SignInTicket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SignInTicket")
            .field("door", &self.door())
            .field("generation", &self.0.generation)
            .field("attempt", &self.0.attempt)
            .finish()
    }
}

pub enum SignInStep {
    Authorize { url: String },

    Exchange { endpoint: Url, form: String },
}

pub struct SignInWork {
    ticket: SignInTicket,
    step: SignInStep,
    asks: Asks,
}

impl SignInWork {
    pub fn ticket(&self) -> &SignInTicket {
        &self.ticket
    }

    pub fn step(&self) -> &SignInStep {
        &self.step
    }

    pub fn exchange_with(&self, transport: &impl TokenTransport) -> Option<Exchanged> {
        let SignInStep::Exchange { endpoint, form } = &self.step else {
            return None;
        };
        let Asks { logins, committed } = &self.asks;
        let open = logins.admits(self.ticket.door(), self.ticket.0.attempt);
        let held = open.map(|revision| committed.holding(revision, true, &mut || {}));
        let answer = match ad_bindings::ad_exchange(
            open.is_some(),
            held == Some(Ok(())),
            held == Some(Err(Unheld::Busy)),
        )
        .unwrap()
        {
            1 => {
                let tokens = transport.exchange(endpoint, form);
                let received = SystemTime::now().duration_since(UNIX_EPOCH).ok();
                Some(tokens.map(|tokens| Answer { tokens, received }))
            }
            2 => None,
            _ => Some(Err(AuthError::StaleSignIn)),
        };
        let ticket = self.ticket.clone();
        Some(Exchanged { ticket, answer })
    }
}

impl fmt::Debug for SignInWork {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let step = match &self.step {
            SignInStep::Authorize { .. } => "authorize",
            SignInStep::Exchange { .. } => "exchange",
        };
        let mut out = f.debug_struct("SignInWork");
        out.field("ticket", &self.ticket).field("step", &step);
        if let SignInStep::Exchange { endpoint, .. } = &self.step {
            out.field("endpoint", &endpoint.as_str());
        }
        out.finish()
    }
}

pub struct Exchanged {
    ticket: SignInTicket,

    answer: Option<Result<Answer, AuthError>>,
}

impl Exchanged {
    pub fn result(&self) -> Result<(), AuthError> {
        match &self.answer {
            Some(answer) => answer.as_ref().map(|_| ()).map_err(|error| *error),
            None => Err(AuthError::StorageBusy),
        }
    }
}

pub(crate) struct Answer {
    tokens: TokenResponse,
    received: Option<Duration>,
}

pub(crate) struct Deferred(pub(crate) Rc<RefCell<Slot>>);

pub(crate) enum Slot {
    Record(Option<(Url, String)>),
    Answer(Option<Result<Answer, AuthError>>),
}

impl Slot {
    fn request(&self, returning: bool) -> u32 {
        let (record, present, success) = match self {
            Slot::Record(request) => (true, request.is_some(), false),
            Slot::Answer(answer) => (false, answer.is_some(), matches!(answer, Some(Ok(_)))),
        };
        ad_bindings::ad_slot(record, present, success, returning).unwrap()
    }
    fn unread(self) -> Option<Answer> {
        match (self.request(true), self) {
            (4, Slot::Answer(Some(Ok(answer)))) => Some(answer),
            (0, _) => None,
            _ => unreachable!(),
        }
    }
}
impl TokenTransport for Deferred {
    fn exchange(&self, endpoint: &Url, form: &str) -> Result<TokenResponse, AuthError> {
        let mut slot = self.0.borrow_mut();
        match (slot.request(false), &mut *slot) {
            (1, Slot::Record(out)) => {
                *out = Some((endpoint.clone(), form.into()));
                Err(AuthError::TokenTransport)
            }
            (2, Slot::Answer(input)) => input
                .take()
                .unwrap()
                .map(|a| a.tokens.received_at(a.received)),
            (3, _) => Err(AuthError::TokenTransport),
            _ => unreachable!(),
        }
    }
}

pub(crate) struct Kept {
    nonce: u64,
    callback: String,
    answer: Option<Answer>,
}

pub(crate) struct Attempt {
    ticket: SignInTicket,

    pub(crate) call: Capability,

    callback: Option<String>,

    request: Option<(Url, String)>,
}

impl<B: LeasedBackend + 'static, D: StoreDirectory + 'static> AccountDoor<'_, B, D> {
    pub fn take_sign_in(&mut self) -> Vec<SignInWork> {
        self.pump();
        if !ad_bindings::ad_drain(self.stamp.busy, self.steps.len().try_into().unwrap()).unwrap() {
            return Vec::new();
        }
        std::mem::take(&mut self.steps)
    }

    pub fn authorized(
        &mut self,
        ticket: &SignInTicket,
        callback: Result<String, AuthError>,
    ) -> Verdict {
        let nonce = self.awaiting(ticket, false);
        let mut callback = Some(callback);
        let mut last = 0;
        loop {
            last =
                ad_bindings::ad_authorize(last, nonce.is_some(), matches!(callback, Some(Ok(_))))
                    .unwrap();
            match last {
                0 => return Verdict::StaleGeneration,
                1 => self.exchange(nonce.unwrap(), callback.take().unwrap().unwrap()),
                2 => {
                    self.controller.cancel_sign_in(nonce.unwrap());
                }
                3 => self.end_attempt(callback.take().unwrap().unwrap_err().into()),
                4 => self.pump(),
                5 => return Verdict::Accepted,
                _ => unreachable!(),
            }
        }
    }
    pub fn exchanged(&mut self, ticket: &SignInTicket, reply: Exchanged) -> Verdict {
        if !ad_bindings::ad_sign_reply(&ticket.0, &reply.ticket.0).unwrap() {
            return Verdict::StaleGeneration;
        }
        let Some(nonce) = self.awaiting(ticket, true) else {
            return Verdict::StaleGeneration;
        };
        let attempt = self.attempt.as_ref().expect("an awaited attempt");
        let callback = attempt.callback.clone().expect("an exchanged callback");
        let next = ad_bindings::ad_answer(reply.answer.is_some(), self.stamp.busy).unwrap();
        if next == 1 {
            let (endpoint, form) = attempt.request.clone().expect("an exchange step's request");
            let ticket = attempt.ticket.clone();
            let step = SignInStep::Exchange { endpoint, form };
            let asks = self.asks();
            crate::shared::enqueue(&mut self.steps, SignInWork { ticket, step, asks });
            return Verdict::Delayed;
        };
        *self.slot.borrow_mut() = Slot::Answer(reply.answer);
        let result = match next == 2 {
            true => Err(AuthError::StorageBusy),
            false => self.controller.complete_callback(nonce, &callback),
        };
        let unread = self.unread();
        self.settle_attempt(nonce, callback, unread, result);
        self.pump();
        Verdict::Accepted
    }

    fn unread(&mut self) -> Option<Answer> {
        std::mem::replace(&mut *self.slot.borrow_mut(), Slot::Record(None)).unread()
    }

    pub(crate) fn begin_sign_in(&mut self, call: Capability) {
        let (active, wrapped) = crate::shared::start_attempt(&mut self.login_state);
        let (logins, revision) = (self.backend.logins(), self.stamp.verified);
        let sequence = self.login_state[0];
        let acquired = !active && logins.reserve(self.id, sequence, revision);
        let action = ad_bindings::ad_begin(active, acquired, self.kept.is_some()).unwrap();
        if action == 0 {
            return self.answer_sign_in(&call, AuthError::SignInInProgress.into());
        }
        let ticket = SignInTicket(
            ad_bindings::ad_sign_ticket(
                (self.id >> 64) as u64,
                self.id as u64,
                self.generation(),
                &self.login_state,
            )
            .unwrap(),
        );
        if action == 1 {
            let kept = self.kept.take().unwrap();
            assert!(ad_bindings::ad_attempt(
                &mut self.login_state,
                1,
                ticket.0.generation,
                kept.nonce,
                wrapped
            )
            .unwrap());
            self.attempt = Some(Attempt {
                ticket: ticket.clone(),
                call: call.clone(),

                callback: None,
                request: None,
            });
            if self.try_exchange(kept).is_ok() {
                return;
            }

            assert!(ad_bindings::ad_attempt(&mut self.login_state, 3, 0, 0, false).unwrap());
            self.attempt = None;
        }
        match self.controller.begin_sign_in() {
            Ok(request) => {
                assert!(ad_bindings::ad_attempt(
                    &mut self.login_state,
                    1,
                    ticket.0.generation,
                    request.nonce_generation,
                    wrapped
                )
                .unwrap());
                let url = request.authorize_url;
                let step = SignInStep::Authorize { url };
                let asks = self.asks();
                crate::shared::enqueue(
                    &mut self.steps,
                    SignInWork {
                        ticket: ticket.clone(),
                        step,
                        asks,
                    },
                );
                self.attempt = Some(Attempt {
                    ticket,
                    call,

                    callback: None,
                    request: None,
                });
            }
            Err(error) => {
                self.backend.logins().release(self.id);
                self.answer_sign_in(&call, error.into())
            }
        }
    }

    fn asks(&self) -> Asks {
        let logins = self.backend.logins().clone();
        let committed = self.committed.clone();
        Asks { logins, committed }
    }

    fn take_attempt(&mut self) -> Option<Attempt> {
        self.backend.logins().release(self.id);
        assert!(ad_bindings::ad_attempt(&mut self.login_state, 3, 0, 0, false).unwrap());
        self.attempt.take()
    }

    pub fn attempt(&self) -> Option<&SignInTicket> {
        self.attempt.as_ref().map(|attempt| &attempt.ticket)
    }

    pub(crate) fn drop_sign_in(&mut self) {
        self.finish_login(false)
    }
    pub(crate) fn end_sign_in(&mut self) {
        self.finish_login(true)
    }
    fn finish_login(&mut self, logout: bool) {
        let nonce = self.login_state[4];
        let (mut last, mut attempt) = (0, None);
        loop {
            last = ad_bindings::ad_end_login(last, logout, attempt.is_some()).unwrap();
            match last {
                0 => return,
                1 => attempt = self.take_attempt(),
                2 => {
                    self.controller.cancel_sign_in(nonce);
                }
                3 => self.conclude(
                    "exactSignIn",
                    &attempt.as_ref().unwrap().call,
                    &AuthError::NoPendingSignIn.into(),
                ),
                4 => self.steps.clear(),
                5 => self.kept = None,
                _ => unreachable!(),
            }
        }
    }
    fn awaiting(&mut self, ticket: &SignInTicket, exchanging: bool) -> Option<u64> {
        self.follow();

        let a = &self.login_state;
        ad_bindings::ad_awaiting(
            (self.id >> 64) as u64,
            self.id as u64,
            a[2],
            a[3],
            ticket.0.door.hi,
            ticket.0.door.lo,
            ticket.0.generation,
            ticket.0.attempt,
            self.generation(),
            a[1],
            exchanging,
        )
        .unwrap()
        .then_some(a[4])
    }

    fn exchange(&mut self, nonce: u64, callback: String) {
        let kept = Kept {
            nonce,
            callback,
            answer: None,
        };
        if let Err(error) = self.try_exchange(kept) {
            self.end_attempt(error.into());
        }
    }

    fn try_exchange(&mut self, kept: Kept) -> Result<(), AuthError> {
        let Kept {
            nonce,
            callback,
            answer,
        } = kept;
        *self.slot.borrow_mut() = match answer {
            Some(answer) => Slot::Answer(Some(Ok(answer))),
            None => Slot::Record(None),
        };
        let result = self.controller.complete_callback(nonce, &callback);
        let after = std::mem::replace(&mut *self.slot.borrow_mut(), Slot::Record(None));
        let next = ad_bindings::ad_try_exchange(
            matches!(after, Slot::Record(Some(_))),
            matches!(result, Err(AuthError::TokenTransport)),
            matches!(result, Err(AuthError::NoPendingSignIn)),
            matches!(result, Err(AuthError::StaleSignIn)),
        )
        .unwrap();
        let unread = match after {
            Slot::Record(Some((endpoint, form))) if next == 1 => {
                let attempt = self.attempt.as_mut().expect("an exchanging attempt");
                assert!(ad_bindings::ad_attempt(&mut self.login_state, 2, 0, 0, false).unwrap());
                attempt.callback = Some(callback);
                attempt.request = Some((endpoint.clone(), form.clone()));
                let ticket = attempt.ticket.clone();
                let step = SignInStep::Exchange { endpoint, form };
                let asks = self.asks();
                crate::shared::enqueue(&mut self.steps, SignInWork { ticket, step, asks });
                return Ok(());
            }
            slot => slot.unread(),
        };
        match result {
            Err(error) if next == 2 => Err(error),
            result => {
                self.settle_attempt(nonce, callback, unread, result);
                Ok(())
            }
        }
    }

    fn settle_attempt(
        &mut self,
        nonce: u64,
        callback: String,
        answer: Option<Answer>,
        result: Result<AuthOutcome, AuthError>,
    ) {
        let outcome = result.unwrap_or_else(AuthOutcome::from);
        if ad_bindings::ad_settle_attempt(outcome.ok, outcome.retryable).unwrap() {
            self.kept = Some(Kept {
                nonce,
                callback,
                answer,
            });
        }
        self.end_attempt(outcome);
    }

    fn end_attempt(&mut self, outcome: AuthOutcome) {
        if let Some(attempt) = self.take_attempt() {
            self.answer_sign_in(&attempt.call, outcome);
        }
    }

    fn answer_sign_in(&mut self, call: &Capability, outcome: AuthOutcome) {
        self.conclude("exactSignIn", call, &outcome);
    }
}

impl DoorCapability {
    pub fn credentialed(&self) -> bool {
        self.credentialed
    }
}
