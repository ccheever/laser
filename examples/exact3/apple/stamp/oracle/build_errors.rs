// Run the unmodified build script inside a disposable workspace. The panic
// hook is restored before comparing results so divergences remain visible.
fn build_errors() -> usize {
    use std::{env, fs, panic};

    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("tools/browser/app.schema.json");
    let apple = root.path().join("apple/app.schema.json");
    let stamp = root.path().join("apple/stamp");
    fs::create_dir_all(&stamp).unwrap();
    fs::create_dir_all(app.parent().unwrap()).unwrap();
    let previous = env::var_os("CARGO_MANIFEST_DIR");
    env::set_var("CARGO_MANIFEST_DIR", &stamp);
    let mut cases = vec![
        (json!({}), json!({}), -4),
        (json!({"properties":{}}), json!({}), -4),
        (
            json!({"properties":{"app":{"x-ios-impact":"scoped"}}}),
            json!({}),
            -4,
        ),
        (
            json!({"properties":{"a":{}}}),
            json!({"properties":{"π":null}}),
            -7,
        ),
    ];
    for invalid in [
        json!(null),
        json!({"x-ios-impact":false}),
        json!({"x-ios-impact":"bad\n\"\\π"}),
    ] {
        let code = if invalid["x-ios-impact"].is_string() {
            -6
        } else {
            -5
        };
        for pointer in [
            "/properties",
            "/properties/app/properties",
            "/properties/host/properties",
            "/properties/host/properties/ios/properties",
        ] {
            let mut input = json!({"properties":{
                "app":{"x-ios-impact":"scoped","properties":{}},
                "host":{"x-ios-impact":"scoped","properties":{
                    "ios":{"x-ios-impact":"scoped","properties":{}}
                }}
            }});
            input.pointer_mut(pointer).unwrap()["quoted.π"] = invalid.clone();
            cases.push((input, json!({}), code));
        }
    }
    for (input, subset, code) in &cases {
        let s = serde_json::to_vec(input).unwrap();
        let other = serde_json::to_vec(subset).unwrap();
        fs::write(&app, &s).unwrap();
        fs::write(&apple, &other).unwrap();
        let hook = panic::take_hook();
        panic::set_hook(Box::new(|_| {}));
        let observed = panic::catch_unwind(original_build::run);
        panic::set_hook(hook);
        let payload = observed.expect_err("the reference should reject this schema");
        let message = payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied())
            .unwrap();
        let cap = s.len().max(other.len());
        let generate = |d: &mut [u8]| {
            ast::ast_generate(
                &s,
                &other,
                &[],
                &mut vec![0; s.len()],
                &mut vec![0; other.len()],
                &mut vec![0; cap],
                &mut vec![0; cap],
                d,
            )
            .unwrap()
        };
        let mut header = [0; 4];
        assert_eq!(generate(&mut header), *code, "{input} {subset}");
        let n = u32::from_le_bytes(header) as usize;
        assert_eq!(n, message.len() + 4, "{input} {subset} {message}");
        let mut d = vec![0; n];
        assert_eq!(generate(&mut d[..n - 1]), *code);
        assert_eq!(d[..4], header);
        assert_eq!(generate(&mut d), *code);
        assert_eq!(&d[4..], message.as_bytes(), "{input} {subset}");
    }
    match previous {
        Some(value) => env::set_var("CARGO_MANIFEST_DIR", value),
        None => env::remove_var("CARGO_MANIFEST_DIR"),
    }
    cases.len()
}
