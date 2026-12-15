// Inputs selected by the independent audit. Harvest public Rust outcomes.
use exact_auth_oauth::{
    committed_revision, AuthConfig, AuthError, AuthSessionController, TokenResponse, TokenTransport,
};
use exact_secrets::{CredentialLease, LeasedBackend, OAuthMemoryStore};

struct Reply(bool);
impl TokenTransport for Reply {
    fn exchange(&self, _: &url::Url, _: &str) -> Result<TokenResponse, AuthError> {
        let extra = if self.0 {
            r#","refresh_token":"fixture-refresh""#
        } else {
            ""
        };
        TokenResponse::from_json(format!(r#"{{"access_token":"fixture-access","token_type":"Bearer","subject":"user","issuer":"https://i"{extra}}}"#).as_bytes())
    }
}
fn main() {
    let store = OAuthMemoryStore::new();
    let lease = store.lease().unwrap();
    let mut rows = vec![];
    for nanos in [4294967294u64, 4294967295, 4294967296, 4294967297] {
        rows.push(format!(r#"{{"v":1,"rev":2,"slot":0,"access_secret":"secret","issuer":"i","subject":"user","expires_at":{{"secs":1,"nanos":{nanos}}}}}"#));
    }
    for cleanup in ["0,1", "2", "1,0", "0,1,2", "1,1", "-1", "null"] {
        rows.push(format!(r#"{{"v":1,"state":"signed_out","rev":2,"access_secret":"secret","cleanup":[{cleanup}]}}"#));
    }
    for (i, s) in rows.iter().enumerate() {
        lease.write_credential("auth.session", Some(s)).unwrap();
        let ok = match committed_revision(&lease) {
            Ok(2) => true,
            Err(AuthError::CorruptSession) => false,
            other => panic!("{s}: {other:?}"),
        };
        println!(
            r#"pub fn test_oa_record_audit_{i}() -> bool:
  facets no_gc, fuel
  var row: FixedArray[u64,12]=fixed_new()
  var dst: FixedArray[u8,256]=fixed_new()
  let ok=oa_record(s: b{s:?},edit r: row.as_mut_slice(),edit dst: dst.as_mut_slice())
  return ok=={ok} and (not ok or row[1]==2)"#
        );
    }
    for (i, fields) in [
        r#""subject":"user","token_type":"Bearer""#,
        r#""subject":"user""#,
        r#""subject":null,"token_type":"Bearer""#,
        r#""subject":"user","token_type":null"#,
    ]
    .iter()
    .enumerate()
    {
        let s = format!(r#"{{"access_token":"fixture-access","issuer":"i",{fields}}}"#);
        let valid = match TokenResponse::from_json(s.as_bytes()) {
            Ok(_) => true,
            Err(AuthError::InvalidTokenResponse) => false,
            Err(e) => panic!("{s}: {e:?}"),
        };
        println!(
            r#"pub fn test_oa_wire_audit_{i}() -> bool:
  facets no_gc, fuel
  var words: FixedArray[u64,7]=fixed_new()
  var dst: FixedArray[u8,256]=fixed_new()
  return oa_token(s: b{s:?},edit t: words.as_mut_slice(),edit dst: dst.as_mut_slice())=={valid}"#
        );
    }
    for has_refresh in [false, true] {
        let store = OAuthMemoryStore::new();
        let config = AuthConfig {
            issuer: "https://i".into(),
            authorization_endpoint: "https://i/a".into(),
            token_endpoint: "https://i/t".into(),
            client_id: "client".into(),
            scopes: vec![],
            callback_uri: "app:/cb".into(),
            access_secret: "secret".into(),
        };
        let mut live = AuthSessionController::new(config, &store, Reply(has_refresh)).unwrap();
        let request = live.begin_sign_in().unwrap();
        live.complete_callback(
            request.nonce_generation,
            &format!("app:/cb?state={}&code=example", request.state),
        )
        .unwrap();
        let available = live.refresh().is_some();
        let span = if has_refresh {
            "oa_span(p: 0,n: 64)"
        } else {
            "0"
        };
        println!(
            r#"pub fn test_oa_refresh_audit_{has_refresh}() -> bool:
  facets no_gc, fuel
  var m: FixedArray[u64,135]=fixed_new()
  m[48]=1
  m[49]=1
  m[59]={span}
  return oa_available(m.as_slice())=={available}"#
        );
    }
}
