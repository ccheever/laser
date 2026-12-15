use exact_grants::Origin;
use exact_pkg_oauth as port;
use rust_ref as stock;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

fn main() {
    let mut seed = 0xb3935acd_u64;
    let grants = BTreeSet::from([
        Origin::new("https", "idp.example", 443),
        Origin::new("http", "[::1]", 80),
        Origin::new("http", "localhost", 80),
        Origin::new("http", "dev", 42),
    ]);
    let mut n = 0usize;
    let mut good = 0usize;
    for i in 0..1_000_000u32 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut pick = |parts: &[&str]| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            parts[((seed >> 32) as usize) % parts.len()].to_owned()
        };
        let scheme = pick(&["https", "http", "HTTPS", "ws", "", "λ", "file"]);
        let host = pick(&[
            "[::1]",
            "localhost",
            "dev",
            "idp.example",
            "IDP.EXAMPLE",
            "@x",
            "x@y",
            "a\u{a0}b",
            "[::1",
            ":",
            "",
            "abc\x7f",
        ]);
        let suffix = pick(&["?t", "#a", "/ok", "\r", "\n", "/a/b", ""]);
        let number = pick(&[
            "", ":0", ":+443", ":65535", ":65536", ":-1", ":42", ":00443", ":", ":1:2",
        ]);
        let mut url = format!("{scheme}://{host}{number}{suffix}/{i}");
        if i % 11 == 0 {
            url = format!("https://idp.example/{i}");
        }
        if i % 13 == 0 {
            url = format!(
                "http://localhost{}/",
                char::from_u32((i / 13) % 256).unwrap()
            );
        }
        let lan = i % 2 == 0;
        assert_eq!(
            format!("{:?}", stock::validate_endpoint_origin(&url, &grants, lan)),
            format!("{:?}", port::validate_endpoint_origin(&url, &grants, lan)),
            "{i} {url:?}"
        );
        let length = [0, 1, 2, 3, 31, 32, 42, 43, 44, 64, 127, 128, 129, 192][(seed % 14) as usize];
        let raw: Vec<u8> = (0..length)
            .map(|j| ((seed >> (j % 8 * 8)) as u8).wrapping_add(j as u8))
            .collect();
        let encoded = stock::base64url_encode(&raw);
        assert_eq!(encoded, port::base64url_encode(&raw), "{i} {raw:?}");
        assert_eq!(
            port::native::derive_pkce_verifier(&raw),
            stock::native::derive_pkce_verifier(&raw),
            "{i} {raw:?}"
        );
        let mut text = encoded.clone();
        match i % 4 {
            0 => text.insert(text.len() / 2, '='),
            1 => text.push(char::from_u32((i / 4) % 256).unwrap()),
            2 => {
                text.pop();
            }
            _ => {}
        }
        assert_eq!(
            stock::base64url_decode(&text).map_err(|e| format!("{e:?}")),
            port::base64url_decode(&text).map_err(|e| format!("{e:?}")),
            "{i} {text:?}"
        );
        assert_eq!(
            stock::pkce_s256_challenge(&text).map_err(|e| format!("{e:?}")),
            port::pkce_s256_challenge(&text).map_err(|e| format!("{e:?}")),
            "{i} {text:?}"
        );
        assert_eq!(
            stock::native::constant_time_state_eq(&text, &encoded),
            port::native::constant_time_state_eq(&text, &encoded),
            "{i} {text:?}"
        );
        let exp = [
            "0",
            "-0",
            "-12",
            "1e2",
            "-1.1",
            "9223372036854775807",
            "-9223372036854775808",
            "9223372036854775808",
            "1e999",
            "null",
            "false",
            "[]",
            "1",
            "2",
            "\"2\"",
        ][(seed as usize >> 11) % 15];
        let aud = [
            r#""c""#,
            r#"[{},null,"c"]"#,
            r#"["\u0063"]"#,
            r#"["\uD800"]"#,
            r#""x""#,
            "[]",
            "true",
        ][(seed as usize >> 20) % 7];
        let mut payload=format!(r#"{{"iss":"x","i\u0073s":"i","aud":{aud},"nonce":"n","exp":{exp},"x":[[],{{"k":[{i},null]}}]}}"#).into_bytes();
        match i % 17 {
            0 => payload.push(0xff),
            1 => payload[(i as usize) % 30] = ((i / 17) % 256) as u8,
            2 => payload.truncate((seed as usize) % payload.len()),
            3 => {
                payload = format!("\r\n {{\"iss\":\"i\", \"aud\":\"c\", \"exp\":{i}}}").into_bytes()
            }
            4 if i % 101 == 0 => {
                let depth = 125 + (seed % 5) as usize;
                payload = format!("{}{}{}", "[".repeat(depth), i, "]".repeat(depth)).into_bytes()
            }
            _ => {}
        }
        let mut token = format!("h.{}.s", stock::base64url_encode(&payload));
        if i % 23 == 0 {
            token.push('.');
        }
        if i % 29 == 0 {
            token.insert(2, '!');
        }
        let now = (i % 4) as i64 - 1;
        let leeway = match i % 7 {
            0 => i64::MAX,
            1 => i64::MIN,
            _ => now,
        };
        let nonce = match i % 3 {
            0 => Some("n"),
            1 => Some("no"),
            _ => None,
        };
        let a = stock::validate_id_token_claims(&token, "i", "c", nonce, now, leeway)
            .map_err(|e| format!("{e:?}"));
        let b = port::validate_id_token_claims(&token, "i", "c", nonce, now, leeway)
            .map_err(|e| format!("{e:?}"));
        assert_eq!(a, b, "i={i} {token:?} {payload:?}");
        good += usize::from(a.is_ok());
        let extra = BTreeMap::from([(
            (if i % 7 == 0 { "StaTE" } else { "login_hint" }).into(),
            text.clone(),
        )]);
        macro_rules! query {
            ($m:ident) => {{
                let cfg = $m::ProviderConfig {
                    issuer: "i".into(),
                    client_id: "c".into(),
                    authorization_endpoint: format!("https://idp.example/auth{suffix}#end"),
                    token_endpoint: "".into(),
                    revocation_endpoint: None,
                    end_session_endpoint: Some("https://idp.example/out?a#b".into()),
                    redirect_uri: "app://go?a=1".into(),
                    require_rfc9207_iss: true,
                    allow_lan_dev_http: false,
                };
                let mut c = $m::OAuthClient::new(cfg);
                let login = c
                    .begin_authorize(
                        &text,
                        "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk",
                        nonce,
                        &extra,
                        &grants,
                    )
                    .map(|v| v.authorize_url)
                    .map_err(|e| format!("{e:?}"));
                let logout = c
                    .build_logout_url(&text, nonce, &suffix, &grants)
                    .map_err(|e| format!("{e:?}"));
                (login, logout)
            }};
        }
        assert_eq!(query!(stock), query!(port), "i={i} {text:?} {suffix:?}");
        n += 1;
    }
    assert!(good > 0 && good < n);
    println!(
        "{}",
        json!({"base64url_encode":n,"base64url_decode":n,"pkce_s256_challenge":n,"derive_pkce_verifier":n,"constant_time_state_eq":n,"validate_endpoint_origin":n,"validate_id_token_claims":n,"begin_authorize":n,"build_logout_url":n})
    );
}
