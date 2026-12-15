fn lookups(root: &Path) {
    use std::fs;
    let core = root.join("core");
    let cache = root.join("a".repeat(64)).join("session/web");
    let checkout = root.join("checkout");
    for dir in [core.join("bin"), cache.clone(), checkout.clone()] {
        fs::create_dir_all(dir).unwrap();
    }
    let exe = core.join("bin/exact");
    let manifest = core.join("manifest.json");
    let installed = cache.join("helper.mjs");
    fs::write(checkout.join("helper.mjs"), "checkout").unwrap();
    let hash = "a".repeat(64);
    let good = format!(r#"{{"parts":{{"browser":{{"sha256":"{hash}"}}}}}}"#);
    let mut docs = vec![
        None,
        Some(good.clone()),
        Some(good.clone()),
        Some(r#"{"parts":{}}"#.into()),
        Some(r#"{"parts":{"browser":{"sha256":"../checkout"}}}"#.into()),
        Some(good.replace(&hash, &hash.to_uppercase())),
        Some(good.replace(&hash, &"f".repeat(63))),
        Some(good.replace(&hash, &"f".repeat(65))),
        Some(good.replace("sha256", r#"sh\u0061256"#)),
        Some(good.replace("browser", "browserX")),
        Some(good.replace("parts", "partsX")),
        Some(good.replace("sha256", "sha256X")),
        Some(good.replace(&hash, &"\\u0061".repeat(64))),
        Some(good.replace(&format!("\"{hash}\""), "null")),
        Some(good.replace(
            &format!("\"{hash}\""),
            &format!("\"{hash}\",\"sha256\":false"),
        )),
        Some(format!("{},\"parts\":null}}", &good[..good.len() - 1])),
        Some(format!("{},\"browser\":[]}}}}", &good[..good.len() - 2])),
        Some(format!("{good} trailing")),
        Some("null".into()),
        Some("{".into()),
        Some(format!(r#"{{"parts":null,{}"#, &good[1..])),
    ];
    docs.push(Some(format!(r#"[[{{"sha256":"{hash}"}}]]"#)));
    docs.push(Some(format!("{},\"other\":true}}}}",&good[..good.len()-2])));
    docs.push(Some(format!(r#"[{{"browser":{{"sha256":"{hash}"}}}}]"#)));
    docs.push(Some(json!(hash).to_string()));
    docs.push(Some(format!(r#"{},"another":false}}"#, &good[..good.len()-1])));
    for other in ["true","17","[]","{}"] {
        docs.push(Some(good.replace(&format!("\"{hash}\""),other)));
    }
    for n in [128,4096] {
        docs.push(Some(good.replace(&hash,&"a".repeat(n))));
    }
    for n in [63,64,65] {
        docs.push(Some(good.replace(&hash,&"\\u0061".repeat(n))));
    }
    for i in 0..12 {
        let mut v = good.clone();
        v.insert_str(
            1,
            &format!("\"ignore\":{}true{},", "[".repeat(i), "]".repeat(i)),
        );
        docs.push(Some(v));
    }
    // Only a direct member is a digest. A later sibling may not supply
    // the value or replace an already read digest under another name.
    let other = "b".repeat(64);
    let direct = json!({"sha256": hash});
    let first_shape = docs.len();
    for browser in [
        json!({"x": direct}),
        json!([direct]),
        json!({"sha256": null, "x": hash}),
        json!({"sha256": hash, "x": other}),
        json!({"sha256": hash, "x": {"sha256": other}}),
        json!({"sha256": [hash]}),
        json!({"sha256": {"x": hash}}),
        json!({"sha256": false, "x": hash}),
    ] {
        docs.push(Some(json!({"parts": {"browser": browser}}).to_string()));
    }
    for (i, doc) in docs.iter().enumerate() {
        if i == 1 || i == 3 || i == first_shape {
            fs::write(&installed, "installed").unwrap();
        }
        if i == 2 {
            fs::remove_file(&installed).unwrap();
        }
        if let Some(d) = doc {
            fs::write(&manifest, d).unwrap();
        }
        let result = helper_at(&exe, &checkout)
            .map(|p| p.strip_prefix(root).unwrap().to_str().unwrap().to_owned());
        println!("{}", json!(["lookup", doc, installed.is_file(), result]));
    }
}
