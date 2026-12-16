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
    assert!(
        result.is_err(),
        "exhausted K retries silently returned Rust maps"
    );
    let mut calls = 0;
    assert!(
        decode(path, false, 1, b"{}", ABI_LIMIT, |_, _, _, _, _, _, _| {
            calls += 1;
            Ok(-4)
        })
        .is_err()
    );
    assert_eq!(calls, 1);

    for keys in [false, true] {
        for status in [-4, -1, 1, 258] {
            assert!(
                decode(path, keys, 1, b"{}", ABI_LIMIT, |_, _, _, _, _, _, _| Ok(
                    status
                ))
                .is_err()
            );
        }
        assert!(
            decode(path, keys, 1, b"{}", ABI_LIMIT, |_, _, _, _, _, _, _| Err(
                cli_k::LaserError::OverflowTrap
            ))
            .is_err()
        );
        assert!(
            decode(path, keys, 1, b"{}", ABI_LIMIT, |_, _, _, rows, _, _, _| {
                rows[..3].copy_from_slice(&[1, 255, 2]);
                Ok(3)
            })
            .is_err()
        );
        let mut entered = false;
        assert!(
            decode(path, keys, 1, b"{}", 2, |_, _, _, _, _, _, _| {
                entered = true;
                Ok(0)
            })
            .is_ok()
        );
        assert!(entered);
        assert!(
            decode(path, keys, 1, b"{}", 1, |_, _, _, _, _, _, _| panic!(
                "over limit"
            ))
            .is_ok()
        );
        FAIL_LOAN.set(true);
        let failed = decode(path, keys, 1, b"{}", ABI_LIMIT, |_, _, _, _, _, _, _| {
            panic!("failed allocation")
        });
        FAIL_LOAN.set(false);
        assert!(failed.is_err());
    }
    let plan = crate::compile(include_str!("../../corpus/surface.contract")).unwrap();
    let extent = loan::surface_loan(&plan).len();
    assert_eq!(shape_extent(&plan), extent as u128);
    assert!(shape_with(&plan, extent - 1, |_, _, _| panic!("oversize plan")).is_ok());
    let mut entered = false;
    assert!(
        shape_with(&plan, extent, |_, _, _| {
            entered = true;
            Ok(0)
        })
        .is_ok()
    );
    assert!(entered);
    let mut calls = 0;
    assert!(
        shape_with(&plan, ABI_LIMIT, |_, _, _| {
            calls += 1;
            Ok(if calls == 1 { -1 } else { 0 })
        })
        .is_ok()
    );
    assert_eq!(calls, 2);
    for status in [-4, -2, -1, 257] {
        assert!(
            matches!(shape_with(&plan,ABI_LIMIT,|_,_,_|Ok(status)), Err(BakeError::Lint {message,..}) if message=="invalid surface plan reply")
        );
    }
    assert!(
        shape_with(&plan, ABI_LIMIT, |_, _, _| Err(
            cli_k::LaserError::OverflowTrap
        ))
        .is_err()
    );
    assert!(
        matches!(shape_with(&plan,ABI_LIMIT,|_,_,dst|{dst.fill(b'x');Ok(dst.len() as i64)}),
        Err(BakeError::Lint {message,..}) if message.len()==256)
    );
    FAIL_LOAN.set(true);
    let failed = shape_with(&plan, ABI_LIMIT, |_, _, _| panic!("failed allocation"));
    FAIL_LOAN.set(false);
    assert!(failed.is_err());
}
thread_local! {
    static FAIL_LOAN: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
}
