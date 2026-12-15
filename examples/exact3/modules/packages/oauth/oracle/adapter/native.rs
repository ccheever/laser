use crate::{
    base64url_encode, validate_endpoint_origin, OAuthClient, OAuthError, ProviderConfig, TokenSet,
    PACKAGE_ID,
};
pub use exact_grants::Origin;
use exact_module_door::lease::{Admission, HostCoordinatorRegistry};
use exact_module_door::{CallOrigin, DoorError, ModuleDoor};
use serde_json::{json, Value as Json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Cryptographically secure randomness source for OAuth CSRF `state` and PKCE `code_verifier`.
pub trait OAuthCsprng: Send {
    fn fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), OAuthError>;
}

/// OS CSPRNG reading cryptographically random bytes from the host OS entropy source.
#[derive(Default)]
pub struct OsCsprng;

impl OAuthCsprng for OsCsprng {
    fn fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), OAuthError> {
        #[cfg(unix)]
        {
            use std::io::Read;
            let mut file: Option<std::fs::File> = None;
            let mut stage = 0;
            let mut failure = None;
            loop {
                stage = k::oa_host(&mut [], 3, stage, failure.is_some()).unwrap();
                match stage {
                    7 => match std::fs::File::open("/dev/urandom") {
                        Ok(handle) => file = Some(handle),
                        Err(e) => {
                            failure = Some(OAuthError::Unavailable(format!(
                                "OS CSPRNG /dev/urandom unavailable: {e}"
                            )))
                        }
                    },
                    8 => {
                        if let Err(e) = file.as_mut().unwrap().read_exact(dest) {
                            failure = Some(OAuthError::Unavailable(format!(
                                "OS CSPRNG read failed: {e}"
                            )));
                        }
                    }
                    9 => return Err(failure.unwrap()),
                    10 => return Ok(()),
                    _ => unreachable!(),
                }
            }
        }
        #[cfg(not(unix))]
        {
            let _ = dest;
            Err(OAuthError::Unavailable(
                "OS CSPRNG requires platform entropy provider on non-Unix targets".into(),
            ))
        }
    }
}

/// Generates a 43-char RFC 7636 base64url token backed by 32 bytes (256 bits) from `rng`.
pub fn generate_csprng_token(rng: &mut dyn OAuthCsprng) -> Result<String, OAuthError> {
    let mut bytes = vec![0u8; usize::try_from(k::oa_entropy_size().unwrap()).unwrap()];
    rng.fill_bytes(&mut bytes)?;
    Ok(base64url_encode(&bytes))
}

/// Options for [`OAuthNativeHost::sign_out_with`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SignOutOptions {
    /// Open the provider's `end_session_endpoint` after revoking tokens to clear the browser session.
    pub end_session: bool,
    /// Optional override for `post_logout_redirect_uri`; defaults to `ProviderConfig::redirect_uri`.
    pub post_logout_redirect_uri: Option<String>,
}

/// Result of [`OAuthNativeHost::sign_out_with`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignOutOutcome {
    /// Whether token revocation ran against `revocation_endpoint`.
    pub revoked: bool,
    /// Whether RP-initiated browser logout completed against `end_session_endpoint`.
    pub end_session_completed: bool,
    /// Populated with `"end_session"` when `end_session` was requested and the browser step
    /// could not finish (or no `end_session_endpoint` is configured); local sign-out still holds.
    pub code: Option<String>,
}

/// Thin OAuth network/browser exchange edge injected into `OAuthNativeHost`.
pub trait OAuthEdge: Send {
    fn exchange_code(
        &mut self,
        authorize_url: &str,
        code_verifier: &str,
        expected_state: &str,
        now_unix_secs: i64,
    ) -> Result<(BTreeMap<String, String>, TokenSet), OAuthError>;

    fn exchange_refresh(
        &mut self,
        token_endpoint: &str,
        refresh_token: &str,
        now_unix_secs: i64,
    ) -> Result<TokenSet, OAuthError>;

    fn revoke_token(&mut self, revocation_endpoint: &str, token: &str) -> Result<(), OAuthError>;

    /// Launches RP-initiated logout at `logout_url` and returns the callback URL (or error if
    /// the provider did not redirect back / no logout bridge is bound).
    fn end_session(
        &mut self,
        _logout_url: &str,
        _post_logout_redirect_uri: &str,
        _expected_state: &str,
    ) -> Result<(), OAuthError> {
        Err(OAuthError::Unavailable(
            "no platform OAuth end-session bridge bound".into(),
        ))
    }

    fn destroy(&mut self);
}

/// Honest refusal edge used when no platform OAuth transport bridge is bound (LLP 1172.008 E12).
#[derive(Default)]
pub struct UnboundOAuthEdge {
    destroyed: bool,
}

impl OAuthEdge for UnboundOAuthEdge {
    fn exchange_code(
        &mut self,
        _authorize_url: &str,
        _code_verifier: &str,
        _expected_state: &str,
        _now_unix_secs: i64,
    ) -> Result<(BTreeMap<String, String>, TokenSet), OAuthError> {
        Err(OAuthError::Unavailable(
            "no platform OAuth exchange bridge bound".into(),
        ))
    }

    fn exchange_refresh(
        &mut self,
        _token_endpoint: &str,
        _refresh_token: &str,
        _now_unix_secs: i64,
    ) -> Result<TokenSet, OAuthError> {
        Err(OAuthError::Unavailable(
            "no platform OAuth refresh bridge bound".into(),
        ))
    }

    fn revoke_token(&mut self, _revocation_endpoint: &str, _token: &str) -> Result<(), OAuthError> {
        Err(OAuthError::Unavailable(
            "no platform OAuth revocation bridge bound".into(),
        ))
    }

    fn destroy(&mut self) {
        self.destroyed = true;
    }
}

/// Derives a valid 43-char RFC 7636 PKCE verifier from caller-supplied CSPRNG bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RefreshFlightHandle {
    session_id: u64,
    generation: u64,
    request_id: u64,
    flight_id: u64,
    auth_epoch: u64,
}

/// Handle returned by [`OAuthNativeHost::begin_refresh`] representing an admitted in-flight
/// token refresh bound to the originating door's `(session_id, generation)`, its `request_id`
/// and the `auth_epoch` it was admitted under. Neither `Clone` nor `Debug`-leaky: the refresh
/// token is printed as `<redacted>`.
pub struct PendingRefreshFlight {
    token_endpoint: String,
    refresh_token: String,
    flight: RefreshFlightHandle,
}

impl PendingRefreshFlight {
    pub fn request_id(&self) -> u64 {
        self.flight.request_id
    }

    pub fn session_id(&self) -> u64 {
        self.flight.session_id
    }

    pub fn generation(&self) -> u64 {
        self.flight.generation
    }

    pub fn token_endpoint(&self) -> &str {
        &self.token_endpoint
    }

    /// The refresh token the platform edge exchanges; never printed.
    pub fn refresh_token(&self) -> &str {
        &self.refresh_token
    }
}

impl fmt::Debug for PendingRefreshFlight {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PendingRefreshFlight")
            .field("session_id", &self.flight.session_id)
            .field("generation", &self.flight.generation)
            .field("request_id", &self.flight.request_id)
            .field("auth_epoch", &self.flight.auth_epoch)
            .field("token_endpoint", &self.token_endpoint)
            .field("refresh_token", &"<redacted>")
            .finish()
    }
}

/// A flight another session's door refused, handed back untouched with its outcome so the
/// door that minted it can still finish it.
pub struct ForeignRefreshFlight {
    pub flight: PendingRefreshFlight,
    pub outcome: Result<TokenSet, OAuthError>,
    pub error: DoorError,
}

/// Why [`OAuthNativeHost::finish_refresh`] did not complete a flight.
pub enum FinishRefreshError {
    /// The flight belongs to another session's door.
    Foreign(Box<ForeignRefreshFlight>),
    /// The flight was refused, or failed, on this door.
    Door(DoorError),
}

impl FinishRefreshError {
    pub fn door_error(&self) -> &DoorError {
        match self {
            Self::Foreign(foreign) => &foreign.error,
            Self::Door(error) => error,
        }
    }
}

impl From<DoorError> for FinishRefreshError {
    fn from(err: DoorError) -> Self {
        Self::Door(err)
    }
}

impl From<FinishRefreshError> for DoorError {
    fn from(err: FinishRefreshError) -> Self {
        match err {
            FinishRefreshError::Foreign(foreign) => foreign.error,
            FinishRefreshError::Door(error) => error,
        }
    }
}

/// Prints the flight redacted and never the outcome's tokens.
impl fmt::Debug for FinishRefreshError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Foreign(foreign) => f
                .debug_struct("Foreign")
                .field("flight", &foreign.flight)
                .field("outcome", &"<redacted>")
                .field("error", &foreign.error)
                .finish(),
            Self::Door(error) => f.debug_tuple("Door").field(error).finish(),
        }
    }
}

/// Session-scoped native host for `@exact/oauth` executing behind `ModuleDoor` (`Binding::Real`).
/// Implements custom `Debug` that redacts all access/refresh tokens.
pub struct OAuthNativeHost<E: OAuthEdge> {
    client: OAuthClient,
    config: ProviderConfig,
    edge: E,
    csprng: Box<dyn OAuthCsprng>,
    granted_origins: BTreeSet<Origin>,
    now_unix_secs: i64,
    words: [u64; 13],
}
use crate::{bytes, k};
pub fn derive_pkce_verifier(seed: &[u8]) -> String {
    String::from_utf8(bytes(|d| k::oa_derive_pkce_verifier(seed, d).unwrap())).unwrap()
}
pub fn constant_time_state_eq(a: &str, b: &str) -> bool {
    k::oa_constant_time_state_eq(a.as_bytes(), b.as_bytes()).unwrap()
}
fn bundle(t: &TokenSet) -> Json {
    json!({"accessToken":t.access_token,"expiresAtSecs":t.expires_at_secs})
}
impl<E: OAuthEdge> fmt::Debug for OAuthNativeHost<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OAuthNativeHost")
            .field("issuer", &self.config.issuer)
            .field("has_tokens", &self.has_tokens())
            .field("rotation_epoch", &self.rotation_epoch())
            .field("auth_epoch", &self.auth_epoch())
            .field("destroyed", &self.is_destroyed())
            .finish()
    }
}
impl<E: OAuthEdge> OAuthNativeHost<E> {
    pub fn new(
        config: ProviderConfig,
        edge: E,
        granted_origins: BTreeSet<Origin>,
        now_unix_secs: i64,
    ) -> Self {
        Self {
            client: OAuthClient::new(config.clone()),
            config,
            edge,
            csprng: Box::new(OsCsprng),
            granted_origins,
            now_unix_secs,
            words: [0; 13],
        }
    }
    pub fn with_csprng(mut self, rng: impl OAuthCsprng + 'static) -> Self {
        self.csprng = Box::new(rng);
        self
    }
    pub fn edge(&self) -> &E {
        &self.edge
    }
    pub fn edge_mut(&mut self) -> &mut E {
        &mut self.edge
    }
    pub fn is_destroyed(&self) -> bool {
        self.words[12] != 0
    }
    pub fn has_tokens(&self) -> bool {
        self.client.words[0] != 0
    }
    pub fn auth_epoch(&self) -> u64 {
        self.words[0]
    }
    pub fn login_id(&self) -> Option<u64> {
        (self.words[1] != 0).then_some(self.words[2])
    }
    pub fn rotation_epoch(&self) -> u64 {
        self.client.words[1]
    }
    pub fn set_clock(&mut self, now: i64) {
        self.now_unix_secs = now;
    }
    pub fn authorize_retry_after_401(&self, id: u64) -> Result<&str, OAuthError> {
        match k::oa_retry(&self.words, id, self.has_tokens()).unwrap() {
            0 => Ok(&self.client.tokens().unwrap().access_token),
            2 => Err(OAuthError::SessionChanged),
            _ => Err(OAuthError::SignedOut),
        }
    }
    fn admit(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        owner: u64,
        op: &str,
        issuer: &str,
    ) -> Result<u64, DoorError> {
        if k::oa_retire(&mut self.words, door.session_id, door.generation).unwrap() {
            door.retire_stale_call(coords, self.words[7]);
        }
        let args = BTreeMap::from([("issuer".into(), json!(issuer))]);
        let (ctx, admission) = door.admit_call(
            coords,
            PACKAGE_ID,
            op,
            &args,
            owner,
            CallOrigin::App,
            false,
            true,
            false,
            None,
            None,
        )?;
        let tag = match admission {
            Admission::Acquired(_) => 1,
            Admission::Inherited(_) => 2,
            _ => 0,
        };
        if k::oa_admitted(tag).unwrap() {
            return Ok(ctx.request_id);
        }
        door.cancel_call(coords, ctx.request_id);
        Err(DoorError::Busy {
            resource: "session".into(),
        })
    }
    pub fn sign_in(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        owner: u64,
        issuer: &str,
    ) -> Result<Json, DoorError> {
        let id = self.admit(door, coords, owner, "signIn", issuer)?;
        let mut state = String::new();
        let mut verifier = String::new();
        let mut pending: Option<crate::PendingAuthorization> = None;
        let mut callback = BTreeMap::<String, String>::new();
        let mut tokens = None;
        let mut completed = 0;
        let mut failure: Option<OAuthError> = None;
        loop {
            let cmd = k::oa_login(
                &mut self.words,
                completed,
                failure.is_some(),
                callback
                    .get("state")
                    .map(String::as_bytes)
                    .unwrap_or_default(),
                state.as_bytes(),
            )
            .unwrap();
            let action = match cmd {
                1 => generate_csprng_token(self.csprng.as_mut()).map(|s| state = s),
                2 => generate_csprng_token(self.csprng.as_mut()).map(|s| verifier = s),
                3 => self
                    .client
                    .begin_authorize(
                        &state,
                        &verifier,
                        None,
                        &BTreeMap::new(),
                        &self.granted_origins,
                    )
                    .map(|p| pending = Some(p)),
                4 => {
                    let p = pending.as_ref().unwrap();
                    self.edge
                        .exchange_code(
                            &p.authorize_url,
                            &p.code_verifier,
                            &p.state,
                            self.now_unix_secs,
                        )
                        .map(|(cb, t)| {
                            callback = cb;
                            tokens = Some(t);
                        })
                }
                5 => self.client.verify_callback(&callback).map(|_| ()),
                6 => self
                    .client
                    .store_tokens(
                        tokens.take().unwrap(),
                        pending.as_ref().unwrap().nonce.as_deref(),
                        self.now_unix_secs,
                    )
                    .map(|_| ()),
                7 => {
                    let value = bundle(self.client.tokens().unwrap());
                    door.deliver_reply(coords, id, &Ok(value.clone()))?;
                    return Ok(value);
                }
                8 => return Err(map_oauth_error(OAuthError::StateMismatch, door, coords, id)),
                9 => return Err(map_oauth_error(failure.unwrap(), door, coords, id)),
                _ => unreachable!(),
            };
            failure = action.err();
            completed = cmd;
        }
    }
    pub fn begin_refresh(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        owner: u64,
        observed: Option<u64>,
    ) -> Result<Result<Json, PendingRefreshFlight>, DoorError> {
        let id = self.admit(door, coords, owner, "refresh", &self.config.issuer.clone())?;
        if k::oa_coalesced(
            &self.words,
            observed.unwrap_or_default(),
            self.rotation_epoch(),
            observed.is_some(),
            self.has_tokens(),
        )
        .unwrap()
        {
            let value = bundle(self.client.tokens().unwrap());
            door.deliver_reply(coords, id, &Ok(value.clone()))?;
            return Ok(Ok(value));
        }
        let (token_endpoint, refresh_token) = self
            .client
            .prepare_refresh(&self.granted_origins)
            .map_err(|e| map_oauth_error(e, door, coords, id))?;
        k::oa_begin_refresh(&mut self.words, door.session_id, door.generation, id).unwrap();
        let w = &self.words;
        let flight = RefreshFlightHandle {
            session_id: w[5],
            generation: w[6],
            request_id: w[7],
            flight_id: w[8],
            auth_epoch: w[9],
        };
        Ok(Err(PendingRefreshFlight {
            token_endpoint,
            refresh_token,
            flight,
        }))
    }
    pub fn finish_refresh(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        pending: PendingRefreshFlight,
        outcome: Result<TokenSet, OAuthError>,
    ) -> Result<Json, FinishRefreshError> {
        let f = pending.flight;
        let data = [
            f.session_id,
            f.generation,
            f.request_id,
            f.flight_id,
            f.auth_epoch,
        ];
        let mut authority = 0;
        loop {
            match k::oa_finish_refresh(
                &mut self.words,
                door.session_id,
                door.generation,
                &data,
                authority,
            )
            .unwrap()
            {
                1 => {
                    return Err(FinishRefreshError::Foreign(Box::new(
                        ForeignRefreshFlight {
                            flight: pending,
                            outcome,
                            error: refresh_flight_error(
                                "ForeignRefreshFlight",
                                "refresh completion does not belong to this session",
                            ),
                        },
                    )));
                }
                2 => return Err(stale_refresh_error().into()),
                3 => {
                    door.retire_stale_call(coords, f.request_id);
                    return Err(refresh_flight_error(
                        "StaleRefreshFlight",
                        "refresh completion belongs to an earlier generation of this session",
                    )
                    .into());
                }
                4 => {
                    return Err(refresh_flight_error(
                        "StaleRefreshFlight",
                        "refresh request is no longer pending on this door",
                    )
                    .into());
                }
                5 => {
                    return Err(map_oauth_error(
                        OAuthError::AuthEpochStale,
                        door,
                        coords,
                        f.request_id,
                    )
                    .into());
                }
                6 => {
                    authority = match door.issue_callback_authority(f.request_id) {
                        Some(a) if a.session_id == f.session_id && a.generation == f.generation => {
                            1
                        }
                        _ => 2,
                    }
                }
                0 => break,
                _ => unreachable!(),
            }
        }
        let mut map = |e| map_oauth_error(e, door, coords, f.request_id);
        let fresh = outcome.map_err(&mut map)?;
        let stored = self
            .client
            .store_tokens(fresh, None, self.now_unix_secs)
            .map_err(&mut map)?;
        k::oa_publish(&mut self.words, 2, stored.rotation_epoch).unwrap();
        let value = bundle(stored);
        door.deliver_reply(coords, f.request_id, &Ok(value.clone()))?;
        Ok(value)
    }
    pub fn refresh_coalesced(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
        owner: u64,
        observed: Option<u64>,
    ) -> Result<Json, DoorError> {
        match self.begin_refresh(door, coords, owner, observed)? {
            Ok(value) => Ok(value),
            Err(pending) => {
                let result = self.edge.exchange_refresh(
                    pending.token_endpoint(),
                    pending.refresh_token(),
                    self.now_unix_secs,
                );
                Ok(self.finish_refresh(door, coords, pending, result)?)
            }
        }
    }
    pub fn sign_out(&mut self) -> Result<(), OAuthError> {
        self.sign_out_with(Default::default()).map(|_| ())
    }
    pub fn sign_out_with(&mut self, options: SignOutOptions) -> Result<SignOutOutcome, OAuthError> {
        k::oa_publish(&mut self.words, 3, 0).unwrap();
        let c = &self.config;
        let t = self.client.tokens();
        let hint = t.and_then(|t| t.id_token.clone());
        let rt = t.and_then(|t| t.refresh_token.as_deref());
        let choice = k::oa_logout(
            0,
            c.revocation_endpoint.is_some(),
            rt.is_some(),
            t.is_some(),
            options.end_session,
            false,
            false,
        )
        .unwrap();
        let result = match choice {
            1 | 2 => {
                let ep = c.revocation_endpoint.as_ref().unwrap();
                let token = if choice == 1 {
                    rt.unwrap()
                } else {
                    &t.unwrap().access_token
                };
                validate_endpoint_origin(ep, &self.granted_origins, c.allow_lan_dev_http)
                    .and_then(|_| self.edge.revoke_token(ep, token))
                    .map(|_| true)
            }
            _ => Ok(false),
        };
        self.client.complete_revocation(true)?;
        let cmd = k::oa_logout(
            1,
            false,
            false,
            false,
            options.end_session,
            result.is_err(),
            false,
        )
        .unwrap();
        let revoked = result?;
        let mut answer = SignOutOutcome {
            revoked,
            end_session_completed: false,
            code: None,
        };
        if cmd == 5 {
            let redirect = options
                .post_logout_redirect_uri
                .as_deref()
                .unwrap_or(&c.redirect_uri);
            let state = generate_csprng_token(self.csprng.as_mut())?;
            let url = self.client.build_logout_url(
                redirect,
                hint.as_deref(),
                &state,
                &self.granted_origins,
            )?;
            let bridge = url.map(|url| self.edge.end_session(&url, redirect, &state));
            let denied = matches!(bridge, Some(Err(OAuthError::UngrantedOrigin(_))));
            match k::oa_logout(
                2,
                false,
                false,
                false,
                true,
                !matches!(bridge, Some(Ok(()))),
                denied,
            )
            .unwrap()
            {
                4 => return Err(bridge.unwrap().unwrap_err()),
                6 => answer.code = Some("end_session".into()),
                7 => answer.end_session_completed = true,
                _ => unreachable!(),
            }
        }
        Ok(answer)
    }
    pub fn destroy(&mut self, door: &mut ModuleDoor, coords: &mut HostCoordinatorRegistry) {
        let mut step = 0;
        loop {
            step = k::oa_host(&mut self.words, 2, step, false).unwrap();
            match step {
                4 => {
                    let _ = self.client.complete_revocation(true);
                }
                5 => self.edge.destroy(),
                6 => {
                    door.destroy(coords);
                }
                10 => break,
                _ => unreachable!(),
            }
        }
    }

    /// Runs the canonical `@exact/oauth` scenario for L0/L1/Real door-alphabet trace parity (E12).
    pub fn run_canonical_scenario(
        &mut self,
        door: &mut ModuleDoor,
        coords: &mut HostCoordinatorRegistry,
    ) -> Result<(Json, Json), DoorError> {
        let issuer = self.config.issuer.clone();
        let (mut signed, mut refreshed, mut failure) = (None, None, None);
        let mut step = 0;
        loop {
            step = k::oa_host(&mut self.words, 1, step, failure.is_some()).unwrap();
            match step {
                1 => match self.sign_in(door, coords, 1, &issuer) {
                    Ok(v) => signed = Some(v),
                    Err(e) => failure = Some(e),
                },
                2 => match self.refresh_coalesced(door, coords, 1, None) {
                    Ok(v) => refreshed = Some(v),
                    Err(e) => failure = Some(e),
                },
                3 => self.destroy(door, coords),
                9 => return Err(failure.unwrap()),
                10 => return Ok((signed.unwrap(), refreshed.unwrap())),
                _ => unreachable!(),
            }
        }
    }
}

fn refresh_flight_error(code: &str, message: &str) -> DoorError {
    DoorError::Custom {
        code: code.into(),
        message: message.into(),
    }
}

pub(super) fn redacted(tag: u32) -> DoorError {
    let image = bytes(|d| k::oa_redact(tag, d).unwrap());
    let mut fields =
        crate::store::fields(&image).map(|s| std::str::from_utf8(s).unwrap().to_owned());
    DoorError::Custom {
        code: fields.next().unwrap(),
        message: fields.next().unwrap(),
    }
}
fn stale_refresh_error() -> DoorError {
    redacted(5)
}

fn map_oauth_error(
    err: OAuthError,
    door: &mut ModuleDoor,
    coords: &mut HostCoordinatorRegistry,
    request_id: u64,
) -> DoorError {
    let tag = match &err {
        OAuthError::StateMismatch => 1,
        OAuthError::IssuerMismatch { .. } => 2,
        OAuthError::TokenExpired { .. } => 3,
        OAuthError::NoRefreshToken => 4,
        OAuthError::AuthEpochStale => 5,
        OAuthError::SessionChanged => 6,
        OAuthError::SignedOut => 7,
        OAuthError::Unavailable(_) => 8,
        OAuthError::UngrantedOrigin(_) => 9,
        OAuthError::InvalidPkce(_) => 10,
        OAuthError::MissingCode => 11,
        OAuthError::InvalidIdToken(_) => 12,
        OAuthError::RevocationRequiredBeforeLogout => 13,
        OAuthError::RevocationFailed(_) => 14,
    };
    let error = redacted(tag);
    let DoorError::Custom { code, .. } = &error else {
        unreachable!()
    };
    let _ = door.deliver_reply(coords, request_id, &Err(code.clone()));
    error
}
