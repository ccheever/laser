fn records() {
    use exact_auth_oauth::committed_revision;
    use exact_secrets::{CredentialLease, LeasedBackend, OAuthMemoryStore};
    let expiry = include_str!("../src/tests/expiry.rs");
    let legacy = expiry
        .split("const METADATA: &str = r#\"")
        .nth(1)
        .unwrap()
        .split("\"#")
        .next()
        .unwrap();
    let mut rows = vec![
        legacy.to_owned(),
        legacy.replace(":101", ":18446744074"),
        legacy.replace(":101", ":18446744073"),
        legacy.replace(":101", ":{\"secs\":18446744073,\"nanos\":709551615}"),
        legacy.replace(":101", ":{\"secs\":18446744073,\"nanos\":709551616}"),
        legacy.replace("\"slot\":0", "\"slot\":2"),
        legacy.replace("\"rev\":1", "\"rev\":0"),
        legacy.replace("\"alice\"", "\"\""),
        legacy.replace("\"v\":1", "\"v\":2"),
        legacy.replace("\"v\":1", "\"v\":1,\"extra\":1"),
        legacy.replace("auth.access", ".bad"),
        legacy.replace("\"v\":1", "\"v\":1,\"v\":1"),
        "{}".into(),
        String::new(),
    ];
    for mask in ["", "0", "1", "0,1", "1,0", "0,0", "2"] {
        rows.push(format!(
            r#"{{"v":1,"state":"signed_out","rev":7,"access_secret":"access","cleanup":[{mask}]}}"#
        ));
    }
    rows.extend([
        r#"[1,"secret",0,9,"","user",null,[1,2],null,4]"#.into(),
        r#"[1,"secret",1,3,"i","user","client",null,null]"#.into(),
        r#"[1,"signed_out",9,"secret",[0,1]]"#.into(),
        r#"[1,"secret",1,3,"i","user","client",null,null,3,0]"#.into(),
        legacy.replace("https://issuer.test", ""),
        "{".into(),
        r#"{"v":1,}"#.into(),
    ]);
    let store = OAuthMemoryStore::new();
    let lease = store.lease().unwrap();
    for (i, s) in rows.iter().enumerate() {
        lease.write_credential("auth.session", Some(s)).unwrap();
        let rev = committed_revision(&lease);
        println!("pub fn test_oa_record_{i}() -> bool:\n  facets no_gc, fuel\n  var r: FixedArray[u64,12]=fixed_new()\n  var dst: FixedArray[u8,384]=fixed_new()\n  let ok=oa_record(s: {},edit r: r.as_mut_slice(),edit dst: dst.as_mut_slice())",bytes(s.as_bytes()));
        if let Ok(v) = rev {
            if s.starts_with('[') {
                println!("  return ok and r[1]=={v}");
                continue;
            }
            println!("  if not ok or r[1]!={v}: return false\n  var serial: FixedArray[u8,384]=fixed_new()\n  let n=oa_encode(r: r.as_slice(),d: dst.as_slice(),edit dst: serial.as_mut_slice())\n  return n=={} and serial.as_slice().eq_at(0,{})",s.len(),bytes(s.as_bytes()));
        } else {
            println!("  return not ok");
        }
    }
}
