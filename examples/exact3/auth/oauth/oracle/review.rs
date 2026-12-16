// Round 2. This is both a Rust vector generator and a separate integration test.
use exact_auth_oauth::{
    AuthConfig, AuthError, AuthSessionController, Prepared, TokenResponse, TokenTransport,
};
use exact_secrets::{CredentialLease, LeasedBackend, OAuthMemoryStore};

struct Fixture(&'static str);
impl TokenTransport for Fixture {
    fn exchange(&self, _: &url::Url, _: &str) -> Result<TokenResponse, AuthError> {
        TokenResponse::from_json(format!(r#"{{"access_token":"fixture-access","refresh_token":"{}","token_type":"Bearer","subject":"alice","issuer":"https://i"}}"#,self.0).as_bytes())
    }
}
fn config() -> AuthConfig {
    AuthConfig {
        issuer: "https://i".into(),
        authorization_endpoint: "https://i/a".into(),
        token_endpoint: "https://i/t".into(),
        client_id: "client".into(),
        scopes: vec![],
        callback_uri: "app:/cb".into(),
        access_secret: "secret".into(),
    }
}
fn login<'a>(
    store: &'a OAuthMemoryStore,
    token: &'static str,
) -> AuthSessionController<'a, OAuthMemoryStore, Fixture> {
    let mut live = AuthSessionController::new(config(), store, Fixture(token)).unwrap();
    let request = live.begin_sign_in().unwrap();
    live.complete_callback(
        request.nonce_generation,
        &format!("app:/cb?state={}&code=example", request.state),
    )
    .unwrap();
    assert_eq!(live.committed(), 1);
    assert_eq!(live.refresh().unwrap().turn(), 0);
    live
}
fn record(store: &OAuthMemoryStore) -> String {
    store
        .lease()
        .unwrap()
        .read_credential("auth.session")
        .unwrap()
        .unwrap()
}
fn foreign_records() -> (String, String) {
    let first = OAuthMemoryStore::new();
    let other = OAuthMemoryStore::new();
    let live = login(&first, "fixture-first");
    let _other = login(&other, "fixture-other");
    let original = record(&first);
    let replacement = record(&other);
    assert_ne!(original, replacement);
    let Prepared::Send(request) = live.begin_refresh().unwrap() else {
        panic!("expected a refresh")
    };
    let completion = request.send(&Fixture("fixture-rotated"));
    first
        .lease()
        .unwrap()
        .write_credential("auth.session", Some(&replacement))
        .unwrap();
    let result = completion.commit(&first);
    assert_eq!(result.result(), Err(AuthError::StaleGeneration));
    assert_eq!(record(&first), replacement);
    (original, replacement)
}
#[test]
fn reviewer_same_turn_foreign_record() {
    foreign_records();
}

#[cfg(not(test))]
fn main() {
    let (first, other) = foreign_records();
    println!(
        r#"pub fn test_oa_refresh_foreign_record() -> bool:
  facets no_gc, fuel
  var m: FixedArray[u64,135]=fixed_new()
  var d: FixedArray[u8,2048]=fixed_new()
  var w: FixedArray[u8,512]=fixed_new()
  if not oa_save(edit m: m.as_mut_slice(),edit d: d.as_mut_slice(),k: OA_REPLY,s: b{first:?}): return false
  if oa_read(edit m: m.as_mut_slice(),edit d: d.as_mut_slice(),edit w: w.as_mut_slice())!=0: return false
  let _=oa_copy(edit m: m.as_mut_slice(),dst: OA_LIVE,src: OA_READ)
  if oa_standing(m: m.as_slice(),d: d.as_slice(),same_store: true)!=0: return false
  if not oa_save(edit m: m.as_mut_slice(),edit d: d.as_mut_slice(),k: OA_REPLY,s: b{other:?}): return false
  m[1]=122
  m[41]=1
  if oa_refresh_step(edit m: m.as_mut_slice(),edit d: d.as_mut_slice(),edit w: w.as_mut_slice())!=13: return false
  if m[49]!=1 or m[73]!=1 or m[51]!=0 or m[75]!=0 or m[42]!=3: return false
  if oa_refresh_step(edit m: m.as_mut_slice(),edit d: d.as_mut_slice(),edit w: w.as_mut_slice())!=0: return false
  if m[2]!=as_u64(OA_StaleGeneration) or m[16]!=1: return false
  m[75]=1
  if oa_standing(m: m.as_slice(),d: d.as_slice(),same_store: true)!=1: return false
  m[51]=2
  return oa_standing(m: m.as_slice(),d: d.as_slice(),same_store: true)==3"#
    );
    for (i, raw) in [
        "https://host:/a",
        "https://a:/x",
        "http://localhost:/",
        "https://host/a",
        "https://host:1/a",
        "https://host:0/a",
        "http://localhost:0/",
    ]
    .iter()
    .enumerate()
    {
        let mut c = config();
        c.authorization_endpoint = raw.to_string();
        let valid = c.validate().is_ok();
        println!("pub fn test_oa_config_port_{i}() -> bool:\n  facets no_gc, fuel\n  var d: FixedArray[u8,128]=fixed_new()");
        if valid {
            let expected = url::Url::parse(raw).unwrap();
            let text = expected.as_str();
            println!(
                r#"  if oa_url(s: b{raw:?},role: 1,edit tmp: d.as_mut_slice())==0: return false
  var a: FixedArray[u8,128]=fixed_new()
  var b: FixedArray[u8,128]=fixed_new()
  let n=oa_http(s: b{raw:?},edit decoded: a.as_mut_slice(),edit mapped: b.as_mut_slice(),edit dst: d.as_mut_slice())
  return n=={} and d.as_slice().eq_at(0,b{text:?})"#,
                text.len()
            );
        } else {
            println!(r#"  return oa_url(s: b{raw:?},role: 1,edit tmp: d.as_mut_slice())==0"#);
        }
    }
    // Cross the 4,000-scalar IDNA scratch boundary without large literals.
    for (i, (unit, count)) in [("a", 3998), ("a", 3999), ("a", 4000), ("é", 4001)]
        .iter()
        .enumerate()
    {
        let mut c = config();
        let prefix = "https://%61";
        c.issuer = format!("{prefix}{}", unit.repeat(*count));
        let valid = c.validate().is_ok();
        let size = c.issuer.len();
        println!(
            r#"pub fn test_oa_config_long_host_{i}() -> bool:
  facets no_gc, fuel
  var s: FixedArray[u8,{size}]=fixed_new()
  var d: FixedArray[u8,16384]=fixed_new()
  var a: FixedArray[u8,16384]=fixed_new()
  var b: FixedArray[u8,16384]=fixed_new()
  var p=gr_put(edit dst: s.as_mut_slice(),p: 0,s: b"{prefix}")
  for j in 0..<{count}:
    p=gr_put(edit dst: s.as_mut_slice(),p:,s: b"{}")
  return p==s.as_slice().len and oa_validate_url(s: s.as_slice(),role: 0,edit tmp: d.as_mut_slice(),edit decoded: a.as_mut_slice(),edit mapped: b.as_mut_slice())=={valid}"#,
            if *unit == "a" { "a" } else { r"\xc3\xa9" }
        );
    }
}
