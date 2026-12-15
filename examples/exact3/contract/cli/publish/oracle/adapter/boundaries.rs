#[cfg(test)]
#[test]
fn publish_transport_boundaries() {
    let path = Path::new("declaration.json");
    assert_eq!(capacity(ABI_LIMIT, 0, ABI_LIMIT), Some(ABI_LIMIT));
    assert_eq!(capacity(ABI_LIMIT + 1, 0, ABI_LIMIT), None);
    assert_eq!(capacity(ABI_LIMIT, ABI_LIMIT, ABI_LIMIT), None);
    for bytes in [
        br#"{"a":[{"name":"x"}]}"#.as_slice(),
        br#"{"x":{"k":["y"]}}"#,
        b"{",
        b"{}",
        b"[]",
    ] {
        for keys in [false, true] {
            let observe = |limit| {
                decode(path, keys, 1, bytes, limit, cli_k::cli_surface_read)
                    .map(|v| v.unwrap_or_default())
                    .map_err(|e| e.message)
            };
            assert_eq!(observe(bytes.len() - 1), observe(ABI_LIMIT));
        }
    }
    let mut tries = 0;
    let result = decode(path, false, 1, b"{}", ABI_LIMIT, |_, _, _, _, _, _, _| {
        tries += 1;
        Ok(-1)
    });
    assert_eq!(tries, 2);
    assert_eq!(result.unwrap(), Some(Default::default()));
    let mut calls = 0;
    assert!(
        decode(path, false, 1, b"{}", ABI_LIMIT, |_, _, _, _, _, _, _| {
            calls += 1;
            Ok(-4)
        })
        .is_err()
    );
    assert_eq!(calls, 1);
}
