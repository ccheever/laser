use exact_auth_oauth::*;
use exact_secrets::{
    CredentialLease, Flight, LeasedBackend, OAuthMemoryStore, SecretError, TypedBackend,
};
use std::sync::Mutex;
struct Journal {
    store: OAuthMemoryStore,
    events: Mutex<Vec<u8>>,
    stop: usize,
    cause: u32,
}
struct Guard<'a, L>(&'a Journal, L);
impl Journal {
    fn log(&self, c: u8) -> Result<(), SecretError> {
        let mut events = self.events.lock().unwrap();
        events.push(c);
        if events.len() == self.stop {
            match self.cause {
                3 => return Err(SecretError::UnavailableBeforeFirstUnlock(String::new())),
                4 => return Err(SecretError::Io(String::new())),
                6 => return Err(SecretError::Busy),
                7 | 17 => assert!(matches!(c, 6 | 7 | 15)),
                _ => unreachable!(),
            }
        }
        if self.cause == 17 && events.len() == self.stop + 1 && c == 8 {
            return Err(SecretError::Io(String::new()));
        }
        Ok(())
    }
    fn written<T>(&self, value: T) -> Result<T, SecretError> {
        if self.events.lock().unwrap().len() == self.stop && matches!(self.cause, 7 | 17) {
            return Err(SecretError::DurabilityUnknown(String::new()));
        }
        Ok(value)
    }
}
impl TypedBackend for Journal {
    fn read_typed(&self, s: &str) -> Result<Option<String>, SecretError> {
        self.store.read_typed(s)
    }
    fn write_typed(&self, s: &str, v: Option<&str>) -> Result<(), SecretError> {
        self.store.write_typed(s, v)
    }
}
impl LeasedBackend for Journal {
    fn lease(&self) -> Result<impl CredentialLease + '_, SecretError> {
        self.log(2)?;
        Ok(Guard(self, self.store.lease()?))
    }
    fn try_lease(&self) -> Result<impl CredentialLease + '_, SecretError> {
        self.log(3)?;
        Ok(Guard(self, self.store.try_lease()?))
    }
    fn try_flight(&self, name: &str) -> Result<Flight, SecretError> {
        self.log(11)?;
        self.store.try_flight(name)
    }
}
impl<L: CredentialLease> CredentialLease for Guard<'_, L> {
    fn read_credential(&self, k: &str) -> Result<Option<String>, SecretError> {
        self.0.log(if k == "auth.session" { 14 } else { 5 })?;
        self.1.read_credential(k)
    }
    fn write_credential(&self, k: &str, v: Option<&str>) -> Result<(), SecretError> {
        self.0.log(if k == "auth.session" { 15 } else { 6 })?;
        self.0.written(self.1.write_credential(k, v)?)
    }
    fn write_credential_if(
        &self,
        k: &str,
        v: Option<&str>,
        permit: &mut dyn FnMut() -> bool,
    ) -> Result<bool, SecretError> {
        self.0.log(7)?;
        self.0.written(self.1.write_credential_if(k, v, permit)?)
    }
    fn confirm_durability(&self) -> Result<(), SecretError> {
        self.0.log(8)?;
        self.1.confirm_durability()
    }
}
struct Fixture<'a>(&'a Journal, std::cell::Cell<Option<AuthError>>);
const BODY:&[u8]=br#"{"access_token":"fixture-access","refresh_token":"fixture-refresh","token_type":"Bearer","subject":"alice","issuer":"https://issuer.test"}"#;
impl TokenTransport for Fixture<'_> {
    fn exchange(&self, _: &url::Url, _: &str) -> Result<TokenResponse, AuthError> {
        self.0.log(10).unwrap();
        if let Some(e) = self.1.take() {
            return Err(e);
        }
        TokenResponse::from_json(BODY)
    }
}
fn run_traces() {
    use AuthError::*;
    let list = include_str!("../tests/session/storage_regressions.rs")
        .split("fn seeded_retryable_exchange")
        .nth(1)
        .unwrap()
        .split("for failure in [")
        .nth(1)
        .unwrap()
        .split("] {")
        .next()
        .unwrap();
    let failures = list
        .lines()
        .filter_map(|s| s.trim().strip_prefix("AuthError::"))
        .map(|s| match s {
            "TokenTransport," => (20, Some(TokenTransport)),
            other => {
                let n: u16 = other
                    .strip_prefix("TokenHttp(")
                    .unwrap()
                    .strip_suffix("),")
                    .unwrap()
                    .parse()
                    .unwrap();
                (65536 + u32::from(n), Some(TokenHttp(n)))
            }
        });
    // Interpose at each lease, metadata, staging and cleanup boundary.
    let injected = (3..=21).filter(|&n| n != 5).flat_map(|stop| {
        [3u32, 4, 6, 7, 17]
            .into_iter()
            .filter(move |&cause| cause < 7 || matches!(stop,10..=13|16..=21))
            .map(move |cause| (if stop > 13 { 2 } else { 0 }, None, stop, cause))
    });
    for (i, (fault, error, stop, cause)) in failures
        .chain([(0, None), (1, None), (2, None), (3, None)])
        .map(|(f, e)| (f, e, 0, 0))
        .chain(injected)
        .enumerate()
    {
        let backend = Journal {
            store: OAuthMemoryStore::new(),
            events: Mutex::new(vec![]),
            stop,
            cause,
        };
        let cfg = AuthConfig {
            issuer: "https://issuer.test".into(),
            authorization_endpoint: "https://issuer.test/authorize".into(),
            token_endpoint: "https://issuer.test/token".into(),
            client_id: "fixture".into(),
            callback_uri: "fixture://login/callback".into(),
            access_secret: "auth.access".into(),
            scopes: vec![],
        };
        let mut live =
            AuthSessionController::new(cfg, &backend, Fixture(&backend, error.into())).unwrap();
        let p = live.begin_sign_in().unwrap();
        let reply = format!(
            "fixture://login/callback?state={}&code=fixture-code",
            p.state
        );
        if fault == 1 {
            assert!(live.cancel_sign_in(p.nonce_generation));
        }
        let first = live.complete_callback(p.nonce_generation, &reply);
        let result = if let Some(expected) = error {
            assert_eq!(first, Err(expected));
            live.complete_callback(p.nonce_generation, &reply)
        } else {
            first
        };
        let result = if fault == 2 {
            result.unwrap();
            live.sign_out()
        } else {
            result
        };
        let code = match result {
            Ok(_) => 0,
            Err(NoPendingSignIn) => 12,
            Err(Locked) => 3,
            Err(Storage) => 4,
            Err(StorageBusy) => 6,
            Err(StorageIndeterminate) => 7,
            Err(CredentialCleanup) => 9,
            other => panic!("{other:?}"),
        };
        if fault == 3 {
            assert_eq!(live.refresh_access(), Ok(Refreshed::Committed));
        }
        let events = backend.events.lock().unwrap();
        println!("pub fn test_oa_trace_{i}() -> bool:\n  facets no_gc, fuel\n  return oa_trace(fault: {fault},stop: {stop},cause: {cause},body: {},events: {},code: {code},generation: {},revision: {},turn: {},signed: {})",bytes(BODY),bytes(&events),live.snapshot().generation,live.committed(),live.turn(),live.snapshot().state==AccountState::SignedIn);
    }
}
fn main() {
    run_traces()
}
fn bytes(s: &[u8]) -> String {
    format!(
        "b\"{}\"",
        s.iter().map(|b| format!("\\x{b:02x}")).collect::<String>()
    )
}
