use exact_pkg_oauth::{native::*, *};
mod emit;
use emit::*;
fn pkce(s: &str) {
    let call = format!(
        "oa_pkce_s256_challenge(verifier: {}, edit dst: dst.as_mut_slice())",
        lit(s)
    );
    match pkce_s256_challenge(s) {
        Ok(v) => emit("pkce", call, v),
        Err(OAuthError::InvalidPkce(_)) => reject("bad_pkce", call),
        _ => unreachable!(),
    }
}
fn reject(name: &str, call: String) {
    use std::cell::Cell;
    thread_local! {static ID: Cell<u32>=const{Cell::new(0)};}
    let n = ID.with(|c| {
        c.set(c.get() + 1);
        c.get()
    });
    println!("pub fn test_{name}_{n}() -> bool:\n  var dst: FixedArray[u8, 256]=fixed_new()\n  return {call}==-2");
}
fn main() {
    cases::run();
    boundaries();
    let src = include_str!("../src/tests.rs");
    let rfc = src.split('"').find(|s| s.starts_with("dBjftJeZ")).unwrap();
    pkce(rfc);
    for n in [0, 42, 43, 127, 128, 129] {
        pkce(&"~".repeat(n));
    }
    pkce(&"!".repeat(43));
    let mut seed = 455u32;
    for n in [0, 1, 2, 3, 4, 32, 55, 56, 63, 64, 65, 128] {
        let bytes: Vec<_> = (0..n)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 24) as u8
            })
            .collect();
        let text = base64url_encode(&bytes);
        emit(
            "encode",
            format!(
                "oa_base64url_encode(s: {}, edit dst: dst.as_mut_slice())",
                lit(&bytes)
            ),
            &text,
        );
        emit(
            "decode",
            format!(
                "oa_base64url_decode(s: {}, edit dst: dst.as_mut_slice())",
                lit(&text)
            ),
            base64url_decode(&text).unwrap(),
        );
        emit(
            "derive",
            format!(
                "oa_derive_pkce_verifier(seed: {}, edit dst: dst.as_mut_slice())",
                lit(&bytes)
            ),
            derive_pkce_verifier(&bytes),
        );
    }
    for text in ["a", "-==_", "____", "==Zg==", "?", "+", "/", "é"] {
        let call = format!(
            "oa_base64url_decode(s: {}, edit dst: dst.as_mut_slice())",
            lit(text)
        );
        match base64url_decode(text) {
            Ok(v) => emit("pad", call, v),
            Err(_) => reject("bad64", call),
        }
    }
    for (a, b) in [
        ("", ""),
        ("a", "b"),
        ("a", "aa"),
        ("aaaa", "baaa"),
        ("state-a", "state-a"),
    ] {
        check(
            "eq",
            format!(
                "oa_constant_time_state_eq(a: {}, b: {})=={}",
                lit(a),
                lit(b),
                constant_time_state_eq(a, b)
            ),
        );
    }
    emit(
        "schema",
        "oa_schema(edit dst: dst.as_mut_slice())".into(),
        serde_json::to_vec(&schema()).unwrap(),
    );
}

mod cases;
use exact_grants::Origin;
use exact_module_door::{lease::HostCoordinatorRegistry, Binding, DoorError, ModuleDoor};
use exact_module_doubles::{L1Reducer, ReducerEffect, ReducerInput, StepEnv};
use exact_module_schema::Target;
use serde_json::{json, Value as Json};
use std::collections::{BTreeMap, BTreeSet};

type Params = BTreeMap<String, String>;
struct Probe {
    client: OAuthClient,
    config: ProviderConfig,
    pending: BTreeSet<String>,
}
impl std::ops::Deref for Probe {
    type Target = OAuthClient;
    fn deref(&self) -> &OAuthClient {
        &self.client
    }
}
impl std::ops::DerefMut for Probe {
    fn deref_mut(&mut self) -> &mut OAuthClient {
        &mut self.client
    }
}
impl Probe {
    fn new(config: ProviderConfig) -> Self {
        Self {
            client: OAuthClient::new(config.clone()),
            config,
            pending: BTreeSet::new(),
        }
    }
    fn begin_authorize(
        &mut self,
        state: &str,
        verifier: &str,
        nonce: Option<&str>,
        params: &Params,
        grants: &BTreeSet<Origin>,
    ) -> Result<PendingAuthorization, OAuthError> {
        let c = &self.config;
        let result = self
            .client
            .begin_authorize(state, verifier, nonce, params, grants);
        let mut extras = vec![];
        for (k, v) in params {
            field(&mut extras, k);
            field(&mut extras, v)
        }
        let call=format!("oa_query(logout: false, endpoint: {}, client: {}, redirect: {}, state: {}, challenge: {}, optional: {}, present: {}, extra: {}, edit dst: dst.as_mut_slice())",lit(&c.authorization_endpoint),lit(&c.client_id),lit(&c.redirect_uri),lit(state),lit(pkce_s256_challenge(verifier).unwrap()),lit(nonce.unwrap_or_default()),nonce.is_some(),lit(extras));
        match &result {
            Ok(value) => {
                emit("authorize", call, &value.authorize_url);
                self.pending.insert(state.to_owned());
            }
            Err(OAuthError::InvalidPkce(message)) => {
                let i = params.keys().position(|k| message.contains(k)).unwrap();
                negative("reserved", call, -3 - i as i64)
            }
            _ => unreachable!(),
        }
        result
    }
    fn verify_callback(
        &mut self,
        params: &Params,
    ) -> Result<(String, PendingAuthorization), OAuthError> {
        let result = self.client.verify_callback(params);
        let known = params.get("state").is_some_and(|v| self.pending.remove(v));
        let expected = match result {
            Ok(_) => 0,
            Err(OAuthError::StateMismatch) => 1,
            Err(OAuthError::IssuerMismatch { .. }) => 2,
            Err(OAuthError::MissingCode) => 3,
            _ => unreachable!(),
        };
        let get = |name: &str| lit(params.get(name).cloned().unwrap_or_default());
        check("callback",format!("oa_callback(known: {known}, required: {}, supplied: {}, expected: {}, actual: {}, code: {})=={expected}",self.config.require_rfc9207_iss,params.contains_key("iss"),lit(&self.config.issuer),get("iss"),get("code")));
        result
    }
    fn store_tokens(
        &mut self,
        t: TokenSet,
        nonce: Option<&str>,
        now: i64,
    ) -> Result<&TokenSet, OAuthError> {
        if let Some(token) = &t.id_token {
            claims(
                token,
                &self.config.issuer,
                &self.config.client_id,
                nonce,
                now,
                60,
            )
        }
        self.client.store_tokens(t, nonce, now)
    }
    fn build_logout_url(
        &self,
        redirect: &str,
        hint: Option<&str>,
        state: &str,
        grants: &BTreeSet<Origin>,
    ) -> Result<Option<String>, OAuthError> {
        let c = &self.config;
        let result = self.client.build_logout_url(redirect, hint, state, grants);
        let ep = c.end_session_endpoint.as_deref().unwrap();
        origin(ep, grants, c.allow_lan_dev_http);
        if let Ok(Some(url)) = &result {
            emit("logout",format!("oa_query(logout: true, endpoint: {}, client: {}, redirect: {}, state: {}, challenge: b\"\", optional: {}, present: {}, extra: b\"\", edit dst: dst.as_mut_slice())",lit(ep),lit(&c.client_id),lit(redirect),lit(state),lit(hint.unwrap_or_default()),hint.is_some()),url)
        }
        result
    }
}
fn negative(name: &str, call: String, expected: i64) {
    check(name,format!("refusal_{name}_{id}()\npub fn refusal_{name}_{id}() -> bool:\n  var dst: FixedArray[u8, 512]=fixed_new()\n  return {call}=={expected}",id=unique()))
}
fn unique() -> usize {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static N: AtomicUsize = AtomicUsize::new(0);
    N.fetch_add(1, Ordering::Relaxed)
}
fn origin(url: &str, grants: &BTreeSet<Origin>, lan: bool) {
    let mut data = vec![];
    for g in grants {
        field(&mut data, &g.scheme);
        field(&mut data, &g.host);
        field(&mut data, g.port.to_string())
    }
    let index = match validate_endpoint_origin(url, grants, lan) {
        Ok(v) => grants.iter().position(|g| g == &v).unwrap() as i64,
        Err(OAuthError::UngrantedOrigin(s)) if s != url => -2,
        Err(OAuthError::UngrantedOrigin(_)) => -1,
        _ => unreachable!(),
    };
    check(
        "origin",
        format!(
            "oa_validate_endpoint_origin(url: {}, grants: {}, lan: {lan})=={index}",
            lit(url),
            lit(data)
        ),
    )
}
fn claims(token: &str, issuer: &str, client: &str, nonce: Option<&str>, now: i64, leeway: i64) {
    let call = format!(
        "oa_payload(token: {}, edit dst: dst.as_mut_slice())",
        lit(token)
    );
    let code = match validate_id_token_claims(token, issuer, client, nonce, now, leeway) {
        Ok(_) => 0,
        Err(OAuthError::IssuerMismatch { .. }) => 2,
        Err(OAuthError::TokenExpired { .. }) => 6,
        Err(OAuthError::InvalidIdToken(s)) => match s.as_str() {
            "aud mismatch" => 3,
            "nonce mismatch" => 4,
            "missing numeric exp claim" => 5,
            "invalid base64url character" => return negative("payload", call, -2),
            s if s.starts_with("ID token") => return negative("payload", call, -3),
            _ => 1,
        },
        _ => unreachable!(),
    };
    let data = base64url_decode(token.split('.').nth(1).unwrap()).unwrap();
    emit("payload", call, &data);
    check("claims",format!("oa_claims(s: {}, issuer: {}, client: {}, nonce: {}, has_nonce: {}, now: {now}, leeway: {leeway})=={code}",lit(data),lit(issuer),lit(client),lit(nonce.unwrap_or_default()),nonce.is_some()))
}

fn finish<E: OAuthEdge>(
    host: &mut OAuthNativeHost<E>,
    door: &mut ModuleDoor,
    coords: &mut HostCoordinatorRegistry,
    f: PendingRefreshFlight,
    outcome: Result<TokenSet, OAuthError>,
) -> Result<Json, FinishRefreshError> {
    let (session, generation, request) = (f.session_id(), f.generation(), f.request_id());
    let (owner, current, epoch, dead) = (
        door.session_id,
        door.generation,
        host.auth_epoch(),
        host.is_destroyed() as u64,
    );
    let result = host.finish_refresh(door, coords, f, outcome);
    let expected = match &result {
        Ok(_) => 0,
        Err(FinishRefreshError::Foreign(_)) => 1,
        Err(FinishRefreshError::Door(DoorError::Custom { code, .. }))
            if code == "StaleRefreshFlight" =>
        {
            3
        }
        Err(FinishRefreshError::Door(DoorError::Custom { code, .. }))
            if code == "AuthEpochStale" =>
        {
            5
        }
        _ => unreachable!(),
    };
    // Normalize private counters. Only same-session, same-generation flights
    // have a meaningful captured epoch in this projection of the public API.
    let captured = epoch - u64::from(!host.has_tokens() && dead == 0 && epoch > 0);
    println!("pub fn test_flight_{}() -> bool:
  var state: FixedArray[u64, 13]=fixed_new()
  var f: FixedArray[u64, 5]=fixed_new()
  state[0]={captured}
  let id=oa_begin_refresh(edit state: state.as_mut_slice(), session: {session}, generation: {generation}, request: {request})
  state[0]={epoch}
  state[12]={dead}
  f[0]={session}
  f[1]={generation}
  f[2]={request}
  f[3]=id
  f[4]={captured}
  let decision=oa_finish_refresh(edit state: state.as_mut_slice(), session: {owner}, generation: {current}, flight: f.as_slice(), authority: 1)
  return decision=={expected} and state[4]=={}",unique(),u8::from(expected==1));
    result
}
fn retry<E: OAuthEdge>(host: &OAuthNativeHost<E>, login: u64) -> Result<&str, OAuthError> {
    let result = host.authorize_retry_after_401(login);
    let expected = match result {
        Ok(_) => 0,
        Err(OAuthError::SignedOut) => 1,
        Err(OAuthError::SessionChanged) => 2,
        _ => unreachable!(),
    };
    println!(
        "pub fn test_retry_{}() -> bool:
  var state: FixedArray[u64, 13]=fixed_new()
  state[1]={}
  state[2]={}
  return oa_retry(state: state.as_slice(), login: {login}, tokens: {})=={expected}",
        unique(),
        host.login_id().is_some() as u8,
        host.login_id().unwrap_or(0),
        host.has_tokens()
    );
    result
}

fn boundaries() {
    let grants = BTreeSet::from([
        Origin::new("https", "idp.example", 443),
        Origin::new("http", "[::1]", 80),
        Origin::new("http", "dev", 42),
        Origin::new("http", "localhost", 80),
    ]);
    for url in [
        "https://IDP.Example",
        "HTTPS://idp.example:443?x#y",
        "https://idp.example:+443",
        "http://[::1]:80",
        "http://[::1]",
        "http://[::1]x",
        "http://[::1",
        "http://localhost",
        "https://other",
        "http://dev:42",
        "bogus",
        "ftp://dev",
        "https:///",
        "https://a@idp.example",
        "https://a\u{2000}b",
        "https://a\x7fb",
        "https://a:65536",
        "https://a:-1",
    ] {
        origin(url, &grants, false);
    }
    origin("http://dev:42", &grants, true);
    for token in ["", "a..b", ".a.b", "a.b.", "a.b.c.d", "a.?.c"] {
        claims(token, "i", "c", None, 0, 0)
    }
    for s in [
        r#"{"iss":"i","aud":[{},1,"c"],"nonce":"n","exp":1}"#,
        r#"{"iss":"i","aud":"c","nonce":"n","exp":0}"#,
        r#"{"iss":"i","aud":"c","nonce":"n","exp":-0}"#,
        r#"{"iss":"i","aud":"c","nonce":"n","exp":9223372036854775808}"#,
        r#"{"iss":"i","aud":"c","nonce":"n","exp":1.1}"#,
        r#"{"iss":"x","\u0069ss":"i","aud":"c","nonce":"n","exp":2}"#,
        r#"{"iss":"i","aud":"c","nonce":"z"}"#,
        r#"{"iss":"i","aud":[]}"#,
        "null",
        "{",
        "[]",
    ] {
        claims(
            &format!("h.{}.s", base64url_encode(s.as_bytes())),
            "i",
            "c",
            Some("n"),
            2,
            1,
        )
    }
    for (exp, leeway) in [(i64::MAX, 1), (i64::MIN, -1)] {
        let s = json!({"iss":"i","aud":"c","exp":exp}).to_string();
        claims(
            &format!("h.{}.s", base64url_encode(s.as_bytes())),
            "i",
            "c",
            None,
            0,
            leeway,
        )
    }
    let mut state = OAuthReducer.initial_state();
    let call = |op: &str, initial: bool, epoch: u64, refresh: bool| {
        format!("oa_reduce(op: {}, epoch: {epoch}, now: 123456, refresh: {refresh}, initial: {initial}, checked: true, edit dst: dst.as_mut_slice())",lit(op))
    };
    emit(
        "initial",
        call("", true, 0, false),
        json!([state.session, state.durable]).to_string(),
    );
    for op in ["refresh", "signIn", "refresh", "other"] {
        let env = StepEnv {
            now_ms: 123456,
            target: Target::Ios,
            provider: "default".into(),
            grants: BTreeSet::new(),
            binding: Binding::Real,
        };
        let input = ReducerInput::Call {
            request_id: 2,
            operation: op.into(),
            args: BTreeMap::new(),
        };
        let (next, effects) = OAuthReducer.step(&state, &input, &env);
        let output = match effects.first() {
            Some(ReducerEffect::Reply {
                result: Ok(value), ..
            }) => json!([next.session["epoch"], next.durable != state.durable, value]).to_string(),
            Some(ReducerEffect::Reply { result: Err(e), .. }) => json!(e).to_string(),
            None => String::new(),
            _ => unreachable!(),
        };
        emit(
            "reducer",
            call(
                op,
                false,
                state.session["epoch"].as_u64().unwrap(),
                state.durable["hasRefresh"].as_bool().unwrap(),
            ),
            output,
        );
        state = next;
    }
}
