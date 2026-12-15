// Harvest validation order and the public &'static str values at run time.
use exact_auth_oauth::{AuthConfig, AuthError};
fn main() {
    let mut c = AuthConfig {
        issuer: "bad".into(),
        authorization_endpoint: "bad".into(),
        token_endpoint: "bad".into(),
        callback_uri: "bad".into(),
        client_id: "".into(),
        scopes: vec![" ".into()],
        access_secret: ".".into(),
    };
    for i in 1..=8 {
        let scopes = if i <= 6 {
            r#"b"\x01\x00\x00\x00 ""#
        } else {
            r#"b"\x01\x00\x00\x00a\x01\x00\x00\x00b""#
        };
        println!(
            r#"pub fn test_oa_config_order_{i}() -> bool:
  facets no_gc, fuel
  var t: FixedArray[u8,256]=fixed_new()
  var a: FixedArray[u8,256]=fixed_new()
  var b: FixedArray[u8,256]=fixed_new()
  var ep: FixedArray[u8,256]=fixed_new()
  var d: FixedArray[u8,256]=fixed_new()
  var m: FixedArray[u64,135]=fixed_new()
  let r=oa_open(issuer: b"{}",auth: b"{}",token: b"{}",callback: b"{}",client: b"{}",secret: b"{}",scopes: {scopes},edit tmp: t.as_mut_slice(),edit decoded: a.as_mut_slice(),edit mapped: b.as_mut_slice(),edit endpoint: ep.as_mut_slice(),edit m: m.as_mut_slice(),edit d: d.as_mut_slice())"#,
            c.issuer,
            c.authorization_endpoint,
            c.token_endpoint,
            c.callback_uri,
            c.client_id,
            c.access_secret
        );
        match c.validate() {
            Err(AuthError::InvalidConfig(help)) => println!(
                r#"  if r!={i} or m[0]!=0: return false
  return oa_help(tag: r,edit dst: d.as_mut_slice())=={} and d.as_slice().eq_at(0,b"{help}")"#,
                help.len()
            ),
            Ok(()) => println!(
                r#"  if r!=0 or oa_len(m[OA_SCOPE])!=3: return false
  return d.as_slice().eq_at(0,b"https://ihttps://a/https://t/idapp:/xsecreta b")"#
            ),
            _ => unreachable!(),
        }
        match i {
            1 => c.issuer = "https://i".into(),
            2 => c.authorization_endpoint = "HTTPS://A".into(),
            3 => c.token_endpoint = "https://T:443".into(),
            4 => c.callback_uri = "app:/x".into(),
            5 => c.client_id = "id".into(),
            6 => c.scopes = vec!["a".into(), "b".into()],
            7 => c.access_secret = "secret".into(),
            _ => (),
        }
    }
}
