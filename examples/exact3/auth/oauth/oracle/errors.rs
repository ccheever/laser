use exact_auth_oauth::{AuthError::*, AuthOutcome};
fn errors() {
    let all = [
        (1, InvalidConfig("bad input")),
        (2, CorruptSession),
        (3, Locked),
        (4, Storage),
        (5, StorageUnavailable),
        (6, StorageBusy),
        (7, StorageIndeterminate),
        (8, CredentialRecovery),
        (9, CredentialCleanup),
        (10, RandomUnavailable),
        (11, SignInInProgress),
        (12, NoPendingSignIn),
        (13, StaleSignIn),
        (14, StaleGeneration),
        (15, InvalidCallback),
        (16, StateMismatch),
        (17, IssuerMismatch),
        (18, AccessDenied),
        (19, AuthorizationRefused),
        (20, TokenTransport),
        (65536, TokenHttp(0)),
        (65936, TokenHttp(400)),
        (65964, TokenHttp(428)),
        (65965, TokenHttp(429)),
        (65966, TokenHttp(430)),
        (66035, TokenHttp(499)),
        (66036, TokenHttp(500)),
        (66037, TokenHttp(501)),
        (131071, TokenHttp(65535)),
        (22, InvalidTokenResponse),
        (23, ExpiredToken),
        (24, GenerationExhausted),
        (25, NoRefreshToken),
        (26, InvalidGrant),
    ];
    for (i, (tag, e)) in all.into_iter().enumerate() {
        let value = AuthOutcome::from(e);
        let both = format!("{}{}", value.code, value.message);
        let info = ((value.retryable as u64) << 63)
            | ((value.code.len() as u64) << 32)
            | both.len() as u64;
        println!("pub fn test_oa_error_{i}() -> bool:\n  facets no_gc, fuel\n  var dst: FixedArray[u8,320]=fixed_new()\n  if oa_error(e: {tag},help: b\"bad input\",display: false,edit dst: dst.as_mut_slice())!={info}: return false\n  if not dst.as_slice().eq_at(0,{}): return false\n  var copy: FixedArray[u8,320]=fixed_new()\n  if as_u32(oa_error(e: {tag},help: b\"bad input\",display: true,edit dst: copy.as_mut_slice()))!={}: return false\n  return copy.as_slice().eq_at(0,{})",bytes(both.as_bytes()),e.to_string().len(),bytes(e.to_string().as_bytes()));
    }
}
