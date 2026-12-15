use crate::shared::Rotation;
use crate::{AccountDoor, DoorCapability, DoorWork};
use exact_auth_oauth::{AuthError, AuthOutcome, Refresh, Refreshed, TokenTransport};
use exact_engine_api::{FailureKind, Reply, Verdict, Work};
use exact_engine_origin::Capability;
use exact_secrets::LeasedBackend;
use exact_store_api::StoreDirectory;
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering::SeqCst};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};
use std::{fmt, mem};

fn joined() -> Duration {
    Duration::from_millis(ad_bindings::ad_join_ms().unwrap())
}

const FRESH: u8 = 0;

const PARKED: u8 = 1;

const SPENT: u8 = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefreshTicket {
    door: u128,
    attempt: u64,
    revision: u64,
    turn: u64,
}

pub struct RefreshWork {
    ticket: RefreshTicket,
    refresh: Refresh,
    rotation: Arc<dyn Rotation>,
    alive: Arc<()>,
}

pub struct Refreshing {
    ticket: RefreshTicket,
    result: Result<Refreshed, AuthError>,
    _alive: Arc<()>,
}

#[derive(Clone)]
pub(crate) struct Resend {
    work: Box<Work<Capability>>,
    turn: Arc<AtomicU64>,
    state: Arc<AtomicU8>,

    retry: bool,
}

struct Parked {
    work: DoorWork,
    reply: Reply,
    revision: u64,
    turn: u64,
    state: Arc<AtomicU8>,
}

#[derive(Default)]
pub(crate) struct Refreshes {
    parked: Vec<Parked>,

    sweep: [u64; 4],
    steps: Vec<RefreshWork>,

    out: Option<Weak<()>>,
    flight: [u64; 6],

    joined: Option<Instant>,

    landed: Option<Refreshing>,
}

impl Refreshes {
    pub(crate) fn waiting(&self) -> bool {
        ad_bindings::ad_waiting(!self.parked.is_empty(), self.landed.is_some()).unwrap()
    }

    pub(crate) fn deadline(&self) -> Option<Instant> {
        match self.waiting() {
            false => None,
            true => Some(self.joined.unwrap_or_else(|| Instant::now() + joined())),
        }
    }

    pub(crate) fn detach(&mut self) {
        self.release_worker(false, true);
    }

    fn release_worker(&mut self, alive: bool, retiring: bool) {
        let mask = ad_bindings::ad_detach(&mut self.flight, alive, retiring).unwrap();
        assert!(mask < 32);
        if mask & 1 != 0 {
            self.out = None
        }
        if mask & 2 != 0 {
            self.parked.clear()
        }
        if mask & 4 != 0 {
            self.steps.clear()
        }
        if mask & 8 != 0 {
            self.joined = None
        }
        if mask & 16 != 0 {
            self.landed = None
        }
    }

    fn snapshot(&mut self) -> std::vec::IntoIter<Parked> {
        mem::take(&mut self.parked).into_iter()
    }
    fn next_slot(&mut self, slots: &mut std::vec::IntoIter<Parked>) -> Option<Parked> {
        // An engine call can re-enter the door. Resume the outer snapshot
        // using its own remaining length after any nested drain.
        assert_eq!(
            ad_bindings::ad_sweep(
                &mut self.sweep,
                2,
                false,
                0,
                0,
                u64::try_from(slots.len()).unwrap()
            )
            .unwrap(),
            2
        );
        match ad_bindings::ad_sweep(&mut self.sweep, 3, false, 0, 0, 0).unwrap() {
            1 => None,
            3 => Some(slots.next().unwrap()),
            4 => panic!("attempt to add with overflow"),
            _ => unreachable!(),
        }
    }
}

impl fmt::Debug for Resend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Resend")
    }
}

impl Resend {
    pub(crate) fn new(work: Work<Capability>) -> Self {
        Self {
            work: Box::new(work),
            turn: Arc::new(AtomicU64::new(0)),
            state: Arc::new(AtomicU8::new(FRESH)),
            retry: false,
        }
    }

    pub(crate) fn sent_at(&self, turn: u64) {
        self.turn.store(turn, SeqCst);
    }

    pub(crate) fn answered(&self) {
        spend(&self.state);
    }

    pub(crate) fn cancelled(&self) -> bool {
        ad_bindings::ad_cancelled(self.state.load(SeqCst)).unwrap()
    }

    pub(crate) fn retry(&self) -> bool {
        self.retry
    }

    fn park(&self) -> bool {
        let parked = self.state.compare_exchange(FRESH, PARKED, SeqCst, SeqCst);
        ad_bindings::ad_can_park(parked.unwrap_or_else(|x| x), self.retry).unwrap()
    }
}

fn spend(state: &AtomicU8) -> u8 {
    let spent = state.try_update(SeqCst, SeqCst, |was| {
        Some(ad_bindings::ad_spend(was).unwrap())
    });
    spent.unwrap_or_else(|was| was)
}

fn retryable(error: AuthError) -> bool {
    ad_bindings::ad_retryable(
        matches!(error, AuthError::TokenHttp(_)),
        AuthOutcome::from(error).retryable,
    )
    .unwrap()
}

impl RefreshWork {
    pub fn ticket(&self) -> &RefreshTicket {
        &self.ticket
    }

    pub fn refresh_with(&self, transport: &impl TokenTransport) -> Refreshing {
        let result = self.rotation.run(&self.refresh, transport);
        Refreshing {
            ticket: self.ticket.clone(),
            result,
            _alive: self.alive.clone(),
        }
    }
}

impl fmt::Debug for RefreshWork {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RefreshWork")
            .field("ticket", &self.ticket)
            .field("refresh", &self.refresh)
            .finish()
    }
}

impl Refreshing {
    pub fn result(&self) -> Result<Refreshed, AuthError> {
        self.result
    }
}

impl<B: LeasedBackend + 'static, D: StoreDirectory + 'static> AccountDoor<'_, B, D> {
    pub fn take_refresh(&mut self) -> Vec<RefreshWork> {
        self.pump();
        if !ad_bindings::ad_drain(self.contended, self.refresh.steps.len().try_into().unwrap())
            .unwrap()
        {
            return Vec::new();
        }
        mem::take(&mut self.refresh.steps)
    }

    pub fn refreshed(&mut self, ticket: &RefreshTicket, done: Refreshing) -> Verdict {
        let words = |t: &RefreshTicket| {
            [
                t.attempt,
                (t.door >> 64) as u64,
                t.door as u64,
                t.revision,
                t.turn,
            ]
        };
        if !ad_bindings::ad_claim(
            &mut self.refresh.flight,
            &words(ticket),
            &words(&done.ticket),
        )
        .unwrap()
        {
            return Verdict::StaleGeneration;
        }
        self.drive_landing(Some(done))
    }
    pub(crate) fn land_held(&mut self) {
        self.drive_landing(None);
    }
    fn drive_landing(&mut self, mut incoming: Option<Refreshing>) -> Verdict {
        let held = incoming.is_none();
        let mut last = 0;
        loop {
            last =
                ad_bindings::ad_landing(last, held, self.refresh.landed.is_some(), self.contended)
                    .unwrap();
            match last {
                0 => return Verdict::StaleGeneration,
                1 => self.follow(),
                2 => self.refresh.landed = incoming.take(),
                3 => {
                    let done = incoming
                        .take()
                        .or_else(|| self.refresh.landed.take())
                        .unwrap();
                    self.land(done)
                }
                4 => self.pump(),
                5 => return Verdict::Accepted,
                6 => return Verdict::Delayed,
                _ => unreachable!(),
            }
        }
    }
    fn land(&mut self, done: Refreshing) {
        assert!(ad_bindings::ad_finish(&mut self.refresh.flight).unwrap());
        self.refresh.out = None;
        self.sort_parked();

        match ad_bindings::ad_land(
            done.result == Ok(Refreshed::Joined),
            done.result == Err(AuthError::StorageBusy),
            done.result.is_err(),
        )
        .unwrap()
        {
            1 => self.refresh.joined = Some(Instant::now() + joined()),
            2 => self.fail_parked(Some((&done.ticket, done.result.unwrap_err()))),
            _ => (),
        }
    }

    pub fn cancel(&mut self, capability: &DoorCapability) {
        let ask = |last, was, same| {
            ad_bindings::ad_unpark(
                last,
                capability.door == self.id,
                capability.resend.is_some(),
                was,
                same,
            )
            .unwrap()
        };
        if ask(0, 0, false) != 1 {
            return;
        }
        let resend = capability.resend.as_ref().unwrap();
        let was = resend
            .state
            .try_update(SeqCst, SeqCst, |v| Some(ad_bindings::ad_cancel(v).unwrap()))
            .unwrap();
        if ask(1, was, false) == 2 {
            let mut slots = self.refresh.snapshot();
            while let Some(parked) = self.refresh.next_slot(&mut slots) {
                if ask(2, was, Arc::ptr_eq(&parked.state, &resend.state)) == 3 {
                    crate::shared::enqueue(&mut self.refresh.parked, parked);
                }
            }
        }
    }
    pub(crate) fn intercept(
        &mut self,
        capability: &DoorCapability,
        reply: &Reply,
    ) -> Option<Verdict> {
        let resend = capability.resend.as_ref()?;

        let status = match reply {
            Reply::Response { status, .. } => *status as u32,
            _ => 0,
        };
        match ad_bindings::ad_intercept(resend.retry, resend.state.load(SeqCst), status).unwrap() {
            0 => return None,
            1 => return Some(Verdict::StaleGeneration),
            2 if ad_bindings::ad_retry_step(
                0,
                0,
                self.controller.refresh().is_some(),
                false,
                false,
            )
            .unwrap()
                != 1 =>
            {
                return None
            }
            2 if ad_bindings::ad_retry_step(1, 0, false, self.admitted(capability), false)
                .unwrap()
                != 2 =>
            {
                return None
            }
            2 => (),
            _ => unreachable!(),
        }
        let turn = resend.turn.load(SeqCst);
        Some(self.park(capability, reply.clone(), turn))
    }

    pub(crate) fn park(&mut self, capability: &DoorCapability, reply: Reply, turn: u64) -> Verdict {
        let Some(resend) = capability.resend.as_ref().filter(|resend| resend.park()) else {
            return Verdict::StaleGeneration;
        };
        let state = resend.state.clone();
        let retry = Resend {
            retry: true,
            ..resend.clone()
        };
        let capability = DoorCapability {
            resend: Some(retry),
            ..capability.clone()
        };
        let work = DoorWork {
            capability,
            work: (*resend.work).clone(),
        };
        let generation = self.generation();
        assert_eq!(
            ad_bindings::ad_sweep(
                &mut self.refresh.sweep,
                0,
                self.refresh.parked.is_empty(),
                self.controller.turn(),
                generation,
                0
            )
            .unwrap(),
            1
        );
        match ad_bindings::ad_parked(PARKED, true, true, turn, self.controller.turn()).unwrap() == 2
        {
            true => {
                spend(&state);
                crate::shared::enqueue(&mut self.work, work);
            }
            false => {
                let parked = Parked {
                    work,
                    reply,
                    revision: self.controller.committed(),
                    turn,
                    state,
                };
                crate::shared::enqueue(&mut self.refresh.parked, parked);
            }
        }
        self.advance_refresh();
        Verdict::Queued
    }

    pub(crate) fn advance_refresh(&mut self) {
        if !ad_bindings::ad_drain(
            self.contended,
            self.refresh.parked.len().try_into().unwrap(),
        )
        .unwrap()
        {
            return;
        }
        self.sort_parked();

        let alive = self
            .refresh
            .out
            .as_ref()
            .is_some_and(|a| a.strong_count() > 0);
        self.refresh.release_worker(alive, false);
        let waiting = self
            .refresh
            .joined
            .is_some_and(|deadline| Instant::now() < deadline);
        let ready = |available, issued, current| {
            ad_bindings::ad_advance_refresh(
                !self.refresh.parked.is_empty(),
                self.contended,
                alive,
                waiting,
                available,
                issued,
                current,
            )
            .unwrap()
        };
        if ready(false, 0, 0) == 0 {
            return;
        }
        let turn = self.controller.turn();
        let refresh = self.controller.refresh();
        match ready(
            refresh.is_some(),
            refresh.as_ref().map_or(0, |r| r.turn()),
            turn,
        ) {
            0 => return,
            1 => {
                self.refresh.joined = None;
                return self.fail_parked(None);
            }
            2 => self.refresh.joined = None,
            _ => unreachable!(),
        }
        let refresh = refresh.unwrap();
        let attempt = ad_bindings::ad_issue(
            &mut self.refresh.flight,
            (self.id >> 64) as u64,
            self.id as u64,
            refresh.revision(),
            turn,
        )
        .unwrap();
        if attempt == 0 {
            panic!("attempt to add with overflow")
        }
        let ticket = RefreshTicket {
            door: self.id,
            attempt,
            revision: refresh.revision(),
            turn,
        };
        let alive = Arc::new(());
        self.refresh.out = Some(Arc::downgrade(&alive));
        let rotation = self.backend.rotation();
        crate::shared::enqueue(
            &mut self.refresh.steps,
            RefreshWork {
                ticket,
                refresh,
                rotation,
                alive,
            },
        );
    }

    fn sort_parked(&mut self) {
        let now = (self.controller.turn(), self.generation());
        if ad_bindings::ad_sweep(&mut self.refresh.sweep, 1, false, now.0, now.1, 0).unwrap() == 1 {
            return;
        }
        let mut slots = self.refresh.snapshot();
        while let Some(parked) = self.refresh.next_slot(&mut slots) {
            let capability = &parked.work.capability;

            let state = parked.state.load(SeqCst);
            let live = self.is_live(capability);
            let admitted = ad_bindings::ad_retry_step(2, state, live, false, false).unwrap() == 1
                && self.admitted(capability);
            match ad_bindings::ad_parked(state, live, admitted, parked.turn, now.0).unwrap() {
                0 => {
                    spend(&parked.state);
                }
                1 => crate::shared::enqueue(&mut self.refresh.parked, parked),
                2 => {
                    parked.state.store(SPENT, SeqCst);
                    crate::shared::enqueue(&mut self.work, parked.work);
                }
                _ => unreachable!(),
            }
        }
    }

    fn fail_parked(&mut self, failed: Option<(&RefreshTicket, AuthError)>) {
        let retryable = failed.is_some_and(|(_, error)| retryable(error));
        let under = failed.map(|(ticket, _)| (ticket.revision, ticket.turn));
        let mut slots = self.refresh.snapshot();
        while let Some(parked) = self.refresh.next_slot(&mut slots) {
            let (rev, turn) = under.unwrap_or_default();
            if !ad_bindings::ad_fail_parked(
                under.is_some(),
                rev,
                turn,
                parked.revision,
                parked.turn,
            )
            .unwrap()
            {
                crate::shared::enqueue(&mut self.refresh.parked, parked);
                continue;
            }
            let reply =
                match ad_bindings::ad_retry_step(3, spend(&parked.state), false, false, retryable)
                    .unwrap()
                {
                    0 => continue,
                    3 => Reply::Failed {
                        kind: FailureKind::Network,
                        message: crate::work::scrubbed(FailureKind::Network),
                    },
                    4 => parked.reply,
                    _ => unreachable!(),
                };
            self.hand_reply(&parked.work.capability, reply);
        }
    }

    #[cfg(debug_assertions)]
    pub fn parked_visits(&self) -> u64 {
        self.refresh.sweep[3]
    }
}
