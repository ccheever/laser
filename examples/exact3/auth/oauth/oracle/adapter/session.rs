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
    let mut t = [0; 3];
    let v = value.unwrap_or_default();
    ffi::oa_stamp(
        value.is_some(),
        v.as_secs(),
        v.subsec_nanos().into(),
        &mut t,
    )
    .unwrap();
    (t[1], t[2])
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
        self.span(self.m[k])
    }
    fn span(&self, x: u64) -> &[u8] {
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
    fn reserve_input(&mut self, op: u64, s: &[u8]) -> Result<usize, AuthError> {
        let loan =
            ffi::oa_input_loan(&self.m, op, s.len() as u64).map_err(|_| AuthError::Storage)?;
        if loan.valid == 0 {
            return Err(AuthError::Storage);
        }
        let size = loan.extent as usize;
        self.d
            .try_reserve_exact(size.saturating_sub(self.d.len()))
            .map_err(|_| AuthError::Storage)?;
        self.d.resize(size, 0);
        Ok(loan.count as usize)
    }
    fn put(&mut self, k: u32, op: u64, s: &[u8]) -> Result<(), AuthError> {
        let count = self.reserve_input(op, s)?;
        if !ffi::oa_save(&mut self.m, &mut self.d, k, &s[..count]).unwrap_or(false) {
            return Err(AuthError::Storage);
        }
        Ok(())
    }
    fn compact(&mut self) -> Result<(), AuthError> {
        // Keep the original offsets intact if the new bank cannot be published.
        let size = ffi::oa_bank_room(self.m[0]).map_err(|_| AuthError::Storage)? as usize;
        if size == 0 {
            return Err(AuthError::Storage);
        }
        let mut next = self.m;
        let mut dst = Vec::new();
        dst.try_reserve_exact(size)
            .map_err(|_| AuthError::Storage)?;
        dst.resize(size, 0);
        if !ffi::oa_compact(&mut next, &self.d, &mut dst).unwrap_or(false) {
            return Err(AuthError::Storage);
        }
        dst.truncate(next[0] as usize);
        self.m = next;
        self.d = dst;
        Ok(())
    }
    fn view(&self) -> AccountSnapshot {
        let mut view = [0; 6];
        ffi::oa_snapshot(&self.m, &mut view).unwrap();
        let state = [
            AccountState::SignedOut,
            AccountState::SignedIn,
            AccountState::Locked,
            AccountState::Unavailable,
        ][view[0] as usize];
        let field = |x| String::from_utf8(self.span(x).to_vec()).unwrap();
        let error = match view[2] {
            0 => String::new(),
            n => AuthOutcome::from(AuthError::from_tag(n as u32)).code.into(),
        };
        AccountSnapshot {
            state,
            generation: view[1],
            issuer: field(view[3]),
            subject: field(view[4]),
            account_key: field(view[5]),
            error,
        }
    }
    fn receive(&mut self, k: u32, answer: TokenResponse) -> Result<(), AuthError> {
        let count = self.reserve_input(0, &answer.raw)?;
        if !ffi::oa_receive(
            &mut self.m,
            &mut self.d,
            k,
            &answer.raw[..count],
            &answer.words,
        )
        .unwrap_or(false)
        {
            return Err(AuthError::Storage);
        }
        Ok(())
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
            let size = ffi::oa_room(self.m[0]).map_err(|_| AuthError::Storage)? as usize;
            if size == 0 {
                return Err(AuthError::Storage);
            }
            work.try_reserve_exact(size.saturating_sub(work.len()))
                .map_err(|_| AuthError::Storage)?;
            self.d
                .try_reserve_exact(size.saturating_sub(self.d.len()))
                .map_err(|_| AuthError::Storage)?;
            work.resize(size, 0);
            self.d.resize(size, 0);
            let action = ffi::oa_step(&mut self.m, &mut self.d, &mut work)
                .map_err(|_| AuthError::Storage)?;
            if action == 0 {
                self.compact()?;
                return match self.m[2] {
                    0 => Ok(flight),
                    1 => Err(help.unwrap()),
                    n => Err(AuthError::from_tag(n as u32)),
                };
            }
            let result = (|| -> Result<(), AuthError> {
                match action {
                    1 => {}
                    18 => (self.m[26], self.m[27]) = clock(now),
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
                            self.put(123, 0, v.as_bytes())?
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
                        let mut bytes = vec![0; ffi::oa_entropy(action).unwrap() as usize];
                        getrandom::fill(&mut bytes).map_err(|_| AuthError::RandomUnavailable)?;
                        self.put(123, 0, &bytes)?;
                    }
                    10 => self.receive(123, self.exchange(transport.unwrap())?)?,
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

// The backing bytes are private to K. Lend one bounded window at a
// time, keeping the potentially much larger scope suffix out of Frame.
fn encode_scopes(values: &[String]) -> Result<Vec<u8>, AuthError> {
    let mut stream = ffi::OaScopeStream::default();
    let mut bytes = Vec::new();
    for value in values {
        for (index, part) in value.as_bytes().chunks(65536).enumerate() {
            let start = stream.written as usize;
            let n = ffi::oa_scope_room(part.len() as u64).map_err(|_| AuthError::Storage)? as usize;
            bytes.try_reserve(n).map_err(|_| AuthError::Storage)?;
            bytes.resize(start + n, 0);
            if !ffi::oa_scope_part(part, index == 0, &mut stream, &mut bytes[start..])
                .unwrap_or(false)
            {
                return Err(AuthError::Storage);
            }
            bytes.truncate(stream.written as usize);
        }
    }
    Ok(bytes)
}

fn publish_url(base: &[u8], mut scopes: &[u8]) -> Result<String, AuthError> {
    let total = base
        .len()
        .checked_add(scopes.len())
        .ok_or(AuthError::Storage)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(total)
        .map_err(|_| AuthError::Storage)?;
    result.resize(total, 0);
    let mut offset = 0;
    loop {
        let (part, rest) = scopes.split_at(scopes.len().min(65536));
        let room = (total - offset).min(u32::MAX as usize);
        let n = ffi::oa_url_window(
            base,
            part,
            offset as u64,
            &mut result[offset..offset + room],
        )
        .map_err(|_| AuthError::Storage)?;
        if n == 0 {
            return Err(AuthError::Storage);
        }
        offset += n as usize;
        if rest.is_empty() {
            break;
        }
        scopes = rest;
    }
    String::from_utf8(result).map_err(|_| AuthError::Storage)
}

pub struct AuthSessionController<'a, B: LeasedBackend, T: TokenTransport> {
    frame: Frame,
    backend: &'a B,
    transport: T,
    snapshot: AccountSnapshot,
    scopes: Vec<u8>,
    unsettled: Option<RefreshCompletion>,
    test_clock: Clock<'a>,
}
impl<'a, B: LeasedBackend, T: TokenTransport> AuthSessionController<'a, B, T> {
    pub fn new(c: AuthConfig, backend: &'a B, transport: T) -> Result<Self, AuthError> {
        let (m, d) = c.checked()?;
        let frame = Frame { m, d };
        let scopes = encode_scopes(&c.scopes)?;
        Ok(Self {
            snapshot: frame.view(),
            scopes,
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
            authorize_url: publish_url(self.frame.bytes(131), &self.scopes)?,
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
        self.frame.put(122, 5, url.as_bytes())?;
        self.drive(5, hook)?;
        Ok(AuthOutcome::success(true))
    }
    pub fn sign_out(&mut self) -> Result<AuthOutcome, AuthError> {
        self.drive(6, None)?;
        Ok(AuthOutcome::success(false))
    }
    fn header(&self, name: &str, op: u64) -> Result<Option<String>, AuthError> {
        let mut f = self.frame.clone();
        f.put(122, op, name.as_bytes())?;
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
    let raw = lease
        .read_credential(SESSION)
        .map_err(|e| secret(e, true))?;
    let mut frame = Frame::empty();
    let bytes = raw.as_deref().unwrap_or("").as_bytes();
    let count = frame.reserve_input(0, bytes)?;
    let tag = ffi::oa_revision(
        raw.is_some(),
        &bytes[..count],
        &mut frame.m[48..60],
        &mut frame.d,
    )
    .map_err(|_| AuthError::Storage)?;
    if tag != 0 {
        return Err(AuthError::from_tag(tag));
    }
    Ok((frame.m[48] != 0).then_some(frame))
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
