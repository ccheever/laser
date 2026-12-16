use super::*;
use std::fmt;

#[derive(Clone, PartialEq, Eq)]
pub struct Refresh(Frame);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refreshed {
    Committed,
    Superseded,
    Joined,
    Revoked,
    SignedOut,
}
pub struct RefreshRequest {
    refresh: Refresh,
    flight: Flight,
}
pub struct RefreshCompletion {
    refresh: Refresh,
    _flight: Flight,
    help: Option<AuthError>,
}
pub enum Commit {
    Done(Result<Refreshed, AuthError>),
    Again(AuthError, RefreshCompletion),
}
pub enum Prepared {
    Send(RefreshRequest),
    Done(Refreshed),
}
fn refreshed(n: u64) -> Refreshed {
    [
        Refreshed::Committed,
        Refreshed::Superseded,
        Refreshed::Joined,
        Refreshed::Revoked,
        Refreshed::SignedOut,
    ][n as usize - 1]
}
impl fmt::Debug for Refresh {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Refresh")
            .field("endpoint", &self.0.text(110))
            .field("revision", &self.revision())
            .field("turn", &self.turn())
            .finish()
    }
}
impl fmt::Debug for RefreshRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("RefreshRequest")
            .field(&self.refresh)
            .finish()
    }
}
impl fmt::Debug for RefreshCompletion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let answer = match self.refresh.0.m[40] {
            0 => Ok(()),
            1 => Err(self.help.unwrap()),
            n => Err(AuthError::from_tag(n as u32)),
        };
        f.debug_struct("RefreshCompletion")
            .field("refresh", &self.refresh)
            .field("answered", &answer.as_ref())
            .finish()
    }
}
impl fmt::Debug for Commit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Done(r) => f.debug_tuple("Done").field(r).finish(),
            Self::Again(e, _) => f.debug_tuple("Again").field(e).finish(),
        }
    }
}
impl Commit {
    pub fn result(&self) -> Result<Refreshed, AuthError> {
        match self {
            Self::Done(r) => *r,
            Self::Again(e, _) => Err(*e),
        }
    }
}

impl Refresh {
    pub fn revision(&self) -> u64 {
        self.0.m[49]
    }
    pub fn turn(&self) -> u64 {
        self.0.m[51]
    }
    fn prepare(&self, backend: &impl LeasedBackend) -> Result<Prepared, AuthError> {
        let mut refresh = self.clone();
        let flight = refresh.0.drive(9, backend, None, None, None, None)?;
        Ok(if refresh.0.m[20] != 0 {
            Prepared::Done(refreshed(refresh.0.m[20]))
        } else {
            Prepared::Send(RefreshRequest {
                refresh,
                flight: flight.unwrap(),
            })
        })
    }
    pub fn run(&self, backend: &impl LeasedBackend, transport: &impl TokenTransport) -> Commit {
        execute(&self.0, 0, None, backend, transport, || self.clone()).0
    }
}
impl RefreshRequest {
    pub fn send(self, transport: &impl TokenTransport) -> RefreshCompletion {
        let Self {
            mut refresh,
            flight,
        } = self;
        let mut help = None;
        loop {
            let error = help.map_or(0, AuthError::tag);
            match ffi::oa_send(&mut refresh.0.m, error).unwrap() {
                10 => match refresh.0.exchange(transport) {
                    Ok(answer) => help = refresh.0.receive(123, answer).err(),
                    Err(e) => help = Some(e),
                },
                18 => {
                    let at = unix_now().ok();
                    let v = at.unwrap_or_default();
                    ffi::oa_stamp(
                        at.is_some(),
                        v.as_secs(),
                        v.subsec_nanos().into(),
                        &mut refresh.0.m[32..35],
                    )
                    .unwrap();
                }
                0 => break,
                _ => unreachable!(),
            }
        }
        // Sending already consumed the request. If the optional second
        // allocation fails, the completion still owns the intact bank.
        let _ = refresh.0.compact();
        RefreshCompletion {
            refresh,
            _flight: flight,
            help,
        }
    }
}
impl RefreshCompletion {
    pub fn commit(self, backend: &impl LeasedBackend) -> Commit {
        self.drive(backend, None)
    }
    fn drive(mut self, backend: &impl LeasedBackend, hook: Hook<'_>) -> Commit {
        let frame = &mut self.refresh.0;
        let r = frame.drive(10, backend, None, None, hook, self.help);
        match r {
            Err(e) if frame.m[16] != 0 => Commit::Again(e, self),
            Err(e) => Commit::Done(Err(e)),
            Ok(_) => Commit::Done(Ok(refreshed(frame.m[20]))),
        }
    }
    #[cfg(test)]
    pub(super) fn commit_with(
        self,
        backend: &impl LeasedBackend,
        judge: impl FnOnce(&Option<Stored>, &Login, bool) -> Standing,
    ) -> Commit {
        self.drive(
            backend,
            Some(Box::new(|f| {
                let mut read = f.clone();
                read.m.copy_within(72..84, 48);
                let stored = (f.m[72] != 0).then_some(Stored(Login(read)));
                f.m[42] = judge(&stored, &Login(f.clone()), f.m[41] != 0) as u64;
            })),
        )
    }
}

// Each slot holds a host guard until the K route consumes or returns it.
fn execute(
    frame: &Frame,
    intent: u32,
    mut pending: Option<RefreshCompletion>,
    backend: &impl LeasedBackend,
    transport: &impl TokenTransport,
    detach: impl Fn() -> Refresh,
) -> (Commit, bool) {
    let mut plan = [0; 4];
    let mut request: Option<RefreshRequest> = None;
    let mut answer = None;
    let mut reload = false;
    loop {
        let again = matches!(answer, Some(Commit::Again(_, _)));
        let revision = pending.as_ref().map_or(0, |c| c.refresh.revision());
        match ffi::oa_route(
            &frame.m,
            intent,
            &mut plan,
            pending.is_some(),
            revision,
            request.is_some(),
            again,
        )
        .unwrap()
        {
            0 => return (answer.unwrap(), reload),
            1 => {
                drop(pending.take());
                match detach().prepare(backend) {
                    Err(e) => answer = Some(Commit::Done(Err(e))),
                    Ok(Prepared::Done(done)) => answer = Some(Commit::Done(Ok(done))),
                    Ok(Prepared::Send(r)) => request = Some(r),
                }
            }
            2 => pending = Some(request.take().unwrap().send(transport)),
            3 => {
                let result = pending.take().unwrap().commit(backend);
                plan[3] = result.result().err().map_or(0, |e| u64::from(e.tag()));
                answer = Some(result);
            }
            4 => {
                if let Some(Commit::Again(_, c)) = answer.take() {
                    pending = Some(c);
                }
                std::thread::sleep(Duration::from_millis(plan[2]));
            }
            5 => reload = true,
            6 => return (Commit::Done(Err(AuthError::NoRefreshToken)), false),
            _ => unreachable!(),
        }
    }
}
pub(super) fn unix_now() -> Result<Duration, AuthError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| AuthError::InvalidTokenResponse)
}
#[cfg(test)]
pub(super) enum Standing {
    Current,
    Superseded,
    Revoked,
    Foreign,
}
#[cfg(test)]
pub(super) fn standing(_: &Option<Stored>, login: &Login, same: bool) -> Standing {
    match ffi::oa_standing(&login.0.m, &login.0.d, same).unwrap() {
        0 => Standing::Current,
        1 => Standing::Superseded,
        2 => Standing::Revoked,
        3 => Standing::Foreign,
        _ => unreachable!(),
    }
}
impl<B: LeasedBackend, T: TokenTransport> AuthSessionController<'_, B, T> {
    pub fn refresh(&self) -> Option<Refresh> {
        let mut f = Frame::empty();
        f.d.resize(self.frame.d.len(), 0);
        ffi::oa_detach(&self.frame.m, &self.frame.d, &mut f.m, &mut f.d)
            .unwrap()
            .then(|| {
                f.d.truncate(f.m[0] as usize);
                Refresh(f)
            })
    }
    pub fn turn(&self) -> u64 {
        self.frame.m[51]
    }
    pub fn begin_refresh(&self) -> Result<Prepared, AuthError> {
        self.refresh()
            .ok_or(AuthError::NoRefreshToken)?
            .prepare(self.backend)
    }
    pub fn complete_refresh(&mut self, c: RefreshCompletion) -> Commit {
        let (answer, reload) = execute(
            &self.frame,
            1,
            Some(c),
            self.backend,
            &self.transport,
            || unreachable!(),
        );
        if reload {
            let _ = self.load_initial();
        }
        answer
    }
    pub fn refresh_access(&mut self) -> Result<Refreshed, AuthError> {
        let pending = self.unsettled.take();
        let (answer, reload) = execute(
            &self.frame,
            2,
            pending,
            self.backend,
            &self.transport,
            || self.refresh().unwrap(),
        );
        let result = answer.result();
        if let Commit::Again(_, c) = answer {
            self.unsettled = Some(c)
        }
        if reload {
            let _ = self.load_initial();
        }
        result
    }
}
