use crate::ffi;
use exact_secrets::SecretError;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthError {
    InvalidConfig(&'static str),
    CorruptSession,
    Locked,
    Storage,
    StorageUnavailable,
    StorageBusy,
    StorageIndeterminate,
    CredentialRecovery,
    CredentialCleanup,
    RandomUnavailable,
    SignInInProgress,
    NoPendingSignIn,
    StaleSignIn,
    StaleGeneration,
    InvalidCallback,
    StateMismatch,
    IssuerMismatch,
    AccessDenied,
    AuthorizationRefused,
    TokenTransport,
    TokenHttp(u16),
    InvalidTokenResponse,
    ExpiredToken,
    GenerationExhausted,
    NoRefreshToken,
    /// The provider refused the grant itself, with an OAuth `invalid_grant` answer.
    InvalidGrant,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthOutcome {
    pub ok: bool,
    pub code: &'static str,
    pub message: String,
    pub retryable: bool,
}

impl AuthError {
    pub(crate) fn tag(self) -> u32 {
        match self {
            Self::InvalidConfig(_) => 1,
            Self::CorruptSession => 2,
            Self::Locked => 3,
            Self::Storage => 4,
            Self::StorageUnavailable => 5,
            Self::StorageBusy => 6,
            Self::StorageIndeterminate => 7,
            Self::CredentialRecovery => 8,
            Self::CredentialCleanup => 9,
            Self::RandomUnavailable => 10,
            Self::SignInInProgress => 11,
            Self::NoPendingSignIn => 12,
            Self::StaleSignIn => 13,
            Self::StaleGeneration => 14,
            Self::InvalidCallback => 15,
            Self::StateMismatch => 16,
            Self::IssuerMismatch => 17,
            Self::AccessDenied => 18,
            Self::AuthorizationRefused => 19,
            Self::TokenTransport => 20,
            Self::TokenHttp(n) => 65536 + u32::from(n),
            Self::InvalidTokenResponse => 22,
            Self::ExpiredToken => 23,
            Self::GenerationExhausted => 24,
            Self::NoRefreshToken => 25,
            Self::InvalidGrant => 26,
        }
    }
    pub(crate) fn from_tag(t: u32) -> Self {
        match t {
            2 => Self::CorruptSession,
            3 => Self::Locked,
            4 => Self::Storage,
            5 => Self::StorageUnavailable,
            6 => Self::StorageBusy,
            7 => Self::StorageIndeterminate,
            8 => Self::CredentialRecovery,
            9 => Self::CredentialCleanup,
            10 => Self::RandomUnavailable,
            11 => Self::SignInInProgress,
            12 => Self::NoPendingSignIn,
            13 => Self::StaleSignIn,
            14 => Self::StaleGeneration,
            15 => Self::InvalidCallback,
            16 => Self::StateMismatch,
            17 => Self::IssuerMismatch,
            18 => Self::AccessDenied,
            19 => Self::AuthorizationRefused,
            20 => Self::TokenTransport,
            22 => Self::InvalidTokenResponse,
            23 => Self::ExpiredToken,
            24 => Self::GenerationExhausted,
            25 => Self::NoRefreshToken,
            26 => Self::InvalidGrant,
            65536..=131071 => Self::TokenHttp((t - 65536) as u16),
            _ => panic!("unknown OAuth tag {t}"),
        }
    }
    fn render(self, display: bool) -> (&'static str, String, bool) {
        let help = match self {
            Self::InvalidConfig(s) => s,
            _ => "",
        };
        let mut dst = vec![0; help.len() + 256];
        let info = ffi::oa_error(self.tag(), help.as_bytes(), display, &mut dst).unwrap();
        let n = ((info >> 32) & 0x7fffffff) as usize;
        let code = match &dst[..n] {
            b"invalid_config" => "invalid_config",
            b"corrupt_session" => "corrupt_session",
            b"locked" => "locked",
            b"storage" => "storage",
            b"storage_unavailable" => "storage_unavailable",
            b"storage_busy" => "storage_busy",
            b"storage_indeterminate" => "storage_indeterminate",
            b"credential_recovery" => "credential_recovery",
            b"credential_cleanup" => "credential_cleanup",
            b"random_unavailable" => "random_unavailable",
            b"sign_in_in_progress" => "sign_in_in_progress",
            b"no_pending_sign_in" => "no_pending_sign_in",
            b"stale_sign_in" => "stale_sign_in",
            b"stale_generation" => "stale_generation",
            b"invalid_callback" => "invalid_callback",
            b"state_mismatch" => "state_mismatch",
            b"issuer_mismatch" => "issuer_mismatch",
            b"access_denied" => "access_denied",
            b"authorization_refused" => "authorization_refused",
            b"token_transport" => "token_transport",
            b"token_http" => "token_http",
            b"invalid_token_response" => "invalid_token_response",
            b"expired_token" => "expired_token",
            b"generation_exhausted" => "generation_exhausted",
            b"no_refresh_token" => "no_refresh_token",
            b"invalid_grant" => "invalid_grant",
            _ => panic!("K diagnostic missing"),
        };
        let start = if display { 0 } else { n };
        (
            code,
            String::from_utf8(dst[start..info as u32 as usize].to_vec()).unwrap(),
            info >> 63 != 0,
        )
    }
}
impl From<AuthError> for AuthOutcome {
    fn from(e: AuthError) -> Self {
        let (code, message, retryable) = e.render(false);
        Self {
            ok: false,
            code,
            message,
            retryable,
        }
    }
}
impl AuthOutcome {
    pub(crate) fn success(login: bool) -> Self {
        let mut buf = [0; 16];
        let n = ffi::oa_success(login, &mut buf).unwrap();
        let code = match &buf[..n as usize] {
            b"signed_in" => "signed_in",
            b"signed_out" => "signed_out",
            _ => unreachable!(),
        };
        Self {
            ok: true,
            code,
            message: String::new(),
            retryable: false,
        }
    }
}
impl std::fmt::Display for AuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.render(true).1)
    }
}
impl std::error::Error for AuthError {}
pub(crate) fn secret(e: SecretError, metadata: bool) -> AuthError {
    let tag = match e {
        SecretError::UnavailableBeforeFirstUnlock(_) => 0,
        SecretError::InvalidName(_) => 1,
        SecretError::Unavailable(_) => 2,
        SecretError::Io(_) => 3,
        SecretError::InvalidData(_) => 4,
        SecretError::Busy => 5,
        SecretError::DurabilityUnknown(_) => 6,
    };
    AuthError::from_tag(ffi::oa_secret_error(tag, metadata).unwrap())
}
impl From<SecretError> for AuthError {
    fn from(e: SecretError) -> Self {
        secret(e, false)
    }
}
