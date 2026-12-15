// The three audit inputs are intentionally separate processes. Never
// build a second multi-gigabyte expected String for a borrowed answer.
use exact_apple_account_origin as rust;
use exact_auth_oauth::AuthConfig;
mod k {
    include!(env!("AO_BINDINGS"));
}
mod port {
    use exact_apple_account_origin::write_record as wide_write_record;
    fn wide_read_record(_: &str) -> ! {
        panic!("the audit record must reach K")
    }
    use super::AuthConfig;
    include!(concat!(env!("AO_ORACLE"), "/adapter/utf8.rs"));
    include!(concat!(env!("AO_ORACLE"), "/adapter/lossy.rs"));
    include!(concat!(env!("AO_ORACLE"), "/adapter/record.rs"));
}
mod fixture {
    include!("fixture.rs.inc");
}
fn main() {
    let case = std::env::args().nth(1).unwrap();
    let n = match case.as_str() {
        "lossy" => {
            let bytes = vec![b'a'; 1_500_000_000];
            let expected = String::from_utf8_lossy(&bytes);
            let got = port::lossy(&bytes);
            assert!(got == expected);
            got.len()
        }
        "view" => {
            let mut bytes = vec![b'a'; (1usize << 32) + 16];
            let expected = std::str::from_utf8(&bytes).unwrap();
            assert!(port::view_text(&bytes).unwrap() == expected);
            bytes[(1usize << 32) + 3] = 0xff;
            let err = std::str::from_utf8(&bytes).unwrap_err();
            assert_eq!(
                port::view_text(&bytes).unwrap_err(),
                format!("{err}; supply UTF-8")
            );
            bytes.len()
        }
        "record" => {
            let mut cfg = fixture::config();
            cfg.scopes = vec!["a".repeat(239_000_000)];
            let s = rust::write_record(&cfg, &[]);
            drop(cfg);
            let (want, grants) = rust::read_record(&s).unwrap();
            let (got, keys) = port::read_record(&s).unwrap();
            assert!(got.scopes == want.scopes && got.scopes.len() == 1);
            assert_eq!(grants, keys);
            assert_eq!(got.issuer, want.issuer);
            assert_eq!(got.authorization_endpoint, want.authorization_endpoint);
            assert_eq!(got.token_endpoint, want.token_endpoint);
            assert_eq!(got.client_id, want.client_id);
            assert_eq!(got.access_secret, want.access_secret);
            assert_eq!(got.callback_uri, want.callback_uri);
            got.scopes[0].len()
        }
        _ => unreachable!(),
    };
    println!("{case} {n}");
}
