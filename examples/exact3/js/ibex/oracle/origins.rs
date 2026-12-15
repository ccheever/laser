use super::*;
use std::io::Write;
#[test]
fn vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_ORIGINS").unwrap()).unwrap();
    let first = "https://API.example.com:443/path";
    let second = "ws://[::1]:8080/stream";
    let actor = IbexActorRuntime::new(
        EngineConfig::default(),
        7,
        ExecutionMode::StatefulActor,
        [first.to_string(), second.to_string()],
    )
    .unwrap();
    for (i, url) in [
        "https://e\u{301}xample.com",
        "https://xn--example-tge.com",
        "https://éxample.com",
        first,
        second,
        "https://api.example.com",
        "https://api.example.com:444",
        "http://api.example.com/",
        "wss://example.com",
        "ftp://example.com",
        "bad",
        "http://127.0.0.1:80/",
        "https://%61pi.example.com",
        "https://",
        "ws://[::1]:8081",
    ]
    .into_iter()
    .enumerate()
    {
        let expected = match actor.check_origin_grant(url) {
            Ok(()) => 0,
            Err(RuntimeFault::ForbiddenGlobal { .. }) => 1,
            Err(RuntimeFault::BadArguments { .. }) => 3,
            _ => panic!(),
        };
        let key = parse_actor_origin(url)
            .map(|v| format!("{}://{}:{}", v.scheme, v.host, v.port))
            .unwrap_or_default();
        writeln!(f,"@export_abi\npub fn test_ibx_origin_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar host: FixedArray[u8, 256]=fixed_new()\n\tvar key: FixedArray[u8, 270]=fixed_new()\n\tvar keys: FixedArray[u8, 200]=fixed_new()\n\tlet a=ibx_insert_origin(edit keys: keys.as_mut_slice(), used: 0, key: b\"https://api.example.com:443\")\n\tlet b=ibx_insert_origin(edit keys: keys.as_mut_slice(), used: a, key: b\"ws://[::1]:8080\")\n\tif b==0 or ibx_insert_origin(edit keys: keys.as_mut_slice(), used: b, key: b\"ws://[::1]:8080\")!=b: return false\n\tlet n=ibx_origin(raw: b\"{raw}\", edit host: host.as_mut_slice(), edit key: key.as_mut_slice())\n\tif n!={} or not gr_eq(a: key.as_slice().take(n),b: b{key:?}): return false\n\treturn ibx_grant(mode: 0, keys: keys.as_slice().take(b),key: key.as_slice().take(n))=={expected}",key.len(),raw=url.as_bytes().iter().map(|b|format!("\\x{b:02x}")).collect::<String>()).unwrap();
    }
}
