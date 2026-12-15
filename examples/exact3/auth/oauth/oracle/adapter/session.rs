use crate::{
    error::secret, ffi, AuthConfig, AuthError, AuthOutcome, TokenResponse, TokenTransport,
};
#[cfg(all(test, unix, not(any(target_vendor = "apple", target_os = "android"))))]
use exact_secrets::SecretError;
use exact_secrets::{CredentialLease, Flight, LeasedBackend};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use url::Url;
#[path = "refresh.rs"]
mod refresh;
pub use refresh::{Commit, Prepared, Refresh, RefreshCompletion, RefreshRequest, Refreshed};
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
const SESSION: &str = "auth.session";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccountState {
    SignedOut,
    SignedIn,
    Locked,
    Unavailable,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccountSnapshot {
    pub state: AccountState,
    pub subject: String,
    pub issuer: String,
    pub account_key: String,
    pub generation: u64,
    pub error: String,
}
#[derive(Debug)]
pub struct PendingAuthRequest {
    pub authorize_url: String,
    pub state: String,
    pub nonce_generation: u64,
}

#[derive(Clone, PartialEq, Eq)]
struct Frame {
    m: [u64; 135],
    d: Vec<u8>,
}
type Clock<'a> = Option<&'a (dyn Fn() -> Duration + Sync)>;
type Hook<'a> = Option<Box<dyn FnOnce(&mut Frame) + 'a>>;
fn nanos(value: Option<Duration>) -> (u64, u64) {
    match value.and_then(|v| u64::try_from(v.as_nanos()).ok()) {
        Some(n) => (n, 0),
        None => (0, 1),
    }
}
fn clock(now: Clock<'_>) -> (u64, u64) {
    nanos(match now {
        Some(f) => Some(f()),
        None => SystemTime::now().duration_since(UNIX_EPOCH).ok(),
    })
}
impl Frame {
    fn empty() -> Self {
        Self {
            m: [0; 135],
            d: vec![],
        }
    }
    fn bytes(&self, k: usize) -> &[u8] {
        let x = self.m[k];
        if x == 0 {
            return &[];
        }
        let p = x as u32 as usize - 1;
        &self.d[p..p + (x >> 32) as usize]
    }
    fn text(&self, k: usize) -> &str {
        std::str::from_utf8(self.bytes(k)).unwrap()
    }
    fn opt(&self, k: usize) -> Option<&str> {
        (self.m[k] != 0).then(|| self.text(k))
    }
    fn put(&mut self, k: u32, s: &[u8]) {
        self.d.resize(self.m[0] as usize + s.len(), 0);
        assert!(ffi::oa_save(&mut self.m, &mut self.d, k, s).unwrap());
    }
    fn compact(&mut self) {
        let mut dst = vec![0; self.m[0] as usize * 2 + 1];
        assert!(ffi::oa_compact(&mut self.m, &self.d, &mut dst).unwrap());
        dst.truncate(self.m[0] as usize);
        self.d = dst;
    }
    fn view(&self) -> AccountSnapshot {
        let state = [
            AccountState::SignedOut,
            AccountState::SignedIn,
            AccountState::Locked,
            AccountState::Unavailable,
        ][self.m[5] as usize];
        let field = |k| {
            if state == AccountState::SignedIn {
                self.text(k).to_owned()
            } else {
                String::new()
            }
        };
        let error = match self.m[6] {
            0 => String::new(),
            n => AuthOutcome::from(AuthError::from_tag(n as u32)).code.into(),
        };
        AccountSnapshot {
            state,
            generation: self.m[4],
            issuer: field(56),
            subject: field(57),
            account_key: field(133),
            error,
        }
    }
    fn receive(&mut self, k: u32, answer: TokenResponse) {
        self.put(k, &answer.raw);
        self.m[32] = answer.receipt.is_some() as u64;
        (self.m[33], self.m[34]) = nanos(answer.receipt);
    }
    fn exchange(&self, transport: &dyn TokenTransport) -> Result<TokenResponse, AuthError> {
        let url = Url::parse(self.text(110)).map_err(|_| AuthError::TokenTransport)?;
        transport.exchange(&url, self.text(131))
    }
    fn drive(
        &mut self,
        op: u64,
        backend: &impl LeasedBackend,
        transport: Option<&dyn TokenTransport>,
        now: Clock<'_>,
        mut hook: Hook<'_>,
        mut help: Option<AuthError>,
    ) -> Result<Option<Flight>, AuthError> {
        let mut lease: Option<Box<dyn CredentialLease + '_>> = None;
        let mut flight = None;
        let mut work = Vec::new();
        self.m[14] = op;
        loop {
            (self.m[26], self.m[27]) = clock(now);
            let size = ffi::oa_room(self.m[0]).unwrap() as usize;
            work.resize(size, 0);
            self.d.resize(size, 0);
            let action = ffi::oa_step(&mut self.m, &mut self.d, &mut work).unwrap();
            if action == 0 {
                self.compact();
                return match self.m[2] {
                    0 => Ok(flight),
                    1 => Err(help.unwrap()),
                    n => Err(AuthError::from_tag(n as u32)),
                };
            }
            let result = (|| -> Result<(), AuthError> {
                match action {
                    1 => {}
                    2 => lease = Some(Box::new(backend.lease()?)),
                    3 => lease = Some(Box::new(backend.try_lease()?)),
                    4 => drop(lease.take()),
                    5 | 14 => {
                        let key = if action == 14 {
                            SESSION
                        } else {
                            self.text(124)
                        };
                        if let Some(v) = lease
                            .as_ref()
                            .unwrap()
                            .read_credential(key)
                            .map_err(|e| secret(e, action == 14))?
                        {
                            self.put(123, v.as_bytes())
                        }
                    }
                    6 | 15 => {
                        let key = if action == 15 {
                            SESSION
                        } else {
                            self.text(124)
                        };
                        lease
                            .as_ref()
                            .unwrap()
                            .write_credential(key, self.opt(125))?;
                    }
                    7 => {
                        let mut error = 0;
                        let installed = lease.as_ref().unwrap().write_credential_if(
                            SESSION,
                            self.opt(125),
                            &mut || {
                                let (at, bad) = clock(now);
                                error =
                                    ffi::oa_expiry(self.m[12], self.m[13], at, bad != 0).unwrap();
                                error == 0
                            },
                        )?;
                        self.m[3] = installed as u64;
                        self.m[36] = u64::from(error);
                    }
                    8 | 17 => lease.as_ref().unwrap().confirm_durability()?,
                    9 | 12 => {
                        let mut bytes = vec![0; if action == 9 { 64 } else { 16 }];
                        getrandom::fill(&mut bytes).map_err(|_| AuthError::RandomUnavailable)?;
                        self.put(123, &bytes);
                    }
                    10 => self.receive(123, self.exchange(transport.unwrap())?),
                    11 => flight = Some(backend.try_flight(self.text(124))?),
                    13 | 16 => {
                        if let Some(f) = hook.take() {
                            f(self)
                        }
                        self.m[3] = 1;
                    }
                    _ => panic!("unknown K request {action}"),
                }
                Ok(())
            })();
            if let Err(e) = result {
                self.m[2] = u64::from(e.tag());
                if matches!(e, AuthError::InvalidConfig(_)) {
                    help = Some(e)
                }
            }
        }
    }
}

pub struct AuthSessionController<'a, B: LeasedBackend, T: TokenTransport> {
    frame: Frame,
    backend: &'a B,
    transport: T,
    snapshot: AccountSnapshot,
    unsettled: Option<RefreshCompletion>,
    test_clock: Clock<'a>,
}
impl<'a, B: LeasedBackend, T: TokenTransport> AuthSessionController<'a, B, T> {
    pub fn new(c: AuthConfig, backend: &'a B, transport: T) -> Result<Self, AuthError> {
        let (scopes, auth, token) = c.checked()?;
        let mut frame = Frame::empty();
        for (k, v) in [
            (108, c.issuer),
            (109, auth),
            (110, token),
            (111, c.client_id),
            (112, c.callback_uri),
            (113, c.access_secret),
        ] {
            frame.put(k, v.as_bytes())
        }
        if !scopes.is_empty() {
            frame.put(114, &scopes)
        }
        Ok(Self {
            snapshot: frame.view(),
            frame,
            backend,
            transport,
            unsettled: None,
            test_clock: None,
        })
    }
    fn drive(&mut self, op: u64, hook: Hook<'_>) -> Result<(), AuthError> {
        let r = self.frame.drive(
            op,
            self.backend,
            Some(&self.transport),
            self.test_clock,
            hook,
            None,
        );
        self.snapshot = self.frame.view();
        r.map(drop)
    }
    pub fn snapshot(&self) -> &AccountSnapshot {
        &self.snapshot
    }
    pub fn load_initial(&mut self) -> Result<&AccountSnapshot, AuthError> {
        self.drive(1, None)?;
        Ok(&self.snapshot)
    }
    pub fn try_follow_store(&mut self) -> Result<bool, AuthError> {
        self.drive(2, None)?;
        Ok(self.frame.m[16] != 0)
    }
    pub fn committed(&self) -> u64 {
        self.frame.m[49]
    }
    pub fn retry_unlock(&mut self) -> Result<&AccountSnapshot, AuthError> {
        self.drive(3, None)?;
        Ok(&self.snapshot)
    }
    pub fn begin_sign_in(&mut self) -> Result<PendingAuthRequest, AuthError> {
        self.drive(4, None)?;
        Ok(PendingAuthRequest {
            authorize_url: self.frame.text(131).into(),
            state: self.frame.text(115).into(),
            nonce_generation: self.frame.m[10],
        })
    }
    pub fn cancel_sign_in(&mut self, nonce: u64) -> bool {
        self.frame.m[15] = nonce;
        self.drive(11, None).unwrap();
        self.frame.m[16] != 0
    }
    pub fn complete_callback(&mut self, nonce: u64, url: &str) -> Result<AuthOutcome, AuthError> {
        self.callback(nonce, url, None)
    }
    #[cfg(test)]
    fn complete_callback_with(
        &mut self,
        nonce: u64,
        url: &str,
        f: impl FnOnce(&str, &str) -> bool,
    ) -> Result<AuthOutcome, AuthError> {
        self.callback(
            nonce,
            url,
            Some(Box::new(|a| a.m[31] = f(a.text(115), a.text(124)) as u64)),
        )
    }
    fn callback(
        &mut self,
        nonce: u64,
        url: &str,
        hook: Hook<'_>,
    ) -> Result<AuthOutcome, AuthError> {
        self.frame.m[15] = nonce;
        self.frame.put(122, url.as_bytes());
        self.drive(5, hook)?;
        Ok(AuthOutcome::success(true))
    }
    pub fn sign_out(&mut self) -> Result<AuthOutcome, AuthError> {
        self.drive(6, None)?;
        Ok(AuthOutcome::success(false))
    }
    fn header(&self, name: &str, op: u64) -> Result<Option<String>, AuthError> {
        let mut f = self.frame.clone();
        f.put(122, name.as_bytes());
        f.drive(op, self.backend, None, self.test_clock, None, None)?;
        Ok(f.opt(132).map(str::to_owned))
    }
    pub fn read_secret_for_header(&self, name: &str) -> Result<Option<String>, AuthError> {
        self.header(name, 7)
    }
    pub fn try_read_secret_for_header(&self, name: &str) -> Result<Option<String>, AuthError> {
        self.header(name, 8)
    }
}

fn metadata(lease: &impl CredentialLease) -> Result<Option<Frame>, AuthError> {
    let Some(raw) = lease
        .read_credential(SESSION)
        .map_err(|e| secret(e, true))?
    else {
        return Ok(None);
    };
    let mut frame = Frame::empty();
    frame.d.resize(raw.len(), 0);
    if !ffi::oa_record(raw.as_bytes(), &mut frame.m[48..60], &mut frame.d).unwrap() {
        return Err(AuthError::CorruptSession);
    }
    Ok(Some(frame))
}
pub fn committed_revision(lease: &impl CredentialLease) -> Result<u64, AuthError> {
    Ok(metadata(lease)?.map_or(0, |f| f.m[49]))
}
#[cfg(test)]
#[derive(PartialEq, Eq)]
struct Login(Frame);
#[cfg(test)]
#[derive(PartialEq, Eq)]
struct Stored(Login);
#[cfg(test)]
impl Stored {
    fn login(&self) -> Option<&Login> {
        (self.0 .0.m[48] == 1).then_some(&self.0)
    }
}
#[cfg(test)]
fn read_record(lease: &impl CredentialLease) -> Result<Option<Stored>, AuthError> {
    Ok(metadata(lease)?.map(|x| Stored(Login(x))))
}
#[cfg(test)]
fn slot_keys(name: &str, slot: u8) -> [String; 2] {
    [0, 1].map(|kind| {
        let mut dst = vec![0; 64];
        let n = ffi::oa_key(name.as_bytes(), kind, slot.into(), &mut dst).unwrap();
        dst.truncate(n as usize);
        String::from_utf8(dst).unwrap()
    })
}
#[cfg(test)]
fn access_tag(raw: &str, access: &str) -> String {
    let mut dst = vec![0; 64];
    assert!(ffi::oa_tag(raw.as_bytes(), access.as_bytes(), &mut dst).unwrap());
    String::from_utf8(dst).unwrap()
}
