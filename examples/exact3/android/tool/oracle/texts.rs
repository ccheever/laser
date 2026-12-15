// Insertion tables: each record inserts one snippet at one byte offset of a
// base text that is valid UTF-8, and holds Rust's answer for the result.
// One K test per table replays every record (oracle/verify.lsrk tv_*).
fn insertion_table(
    tag: &str,
    base: &str,
    snippets: &[&str],
    check: &str,
    mut answer: impl FnMut(&str) -> Vec<u8>,
) {
    let mut ins = Vec::new();
    for s in snippets {
        assert!(s.len() < 256);
        ins.push(s.len() as u8);
        ins.extend_from_slice(s.as_bytes());
    }
    let mut table = String::new();
    let mut records = 0;
    for pos in (0..=base.len()).filter(|&p| base.is_char_boundary(p)) {
        for (i, s) in snippets.iter().enumerate() {
            let text = format!("{}{s}{}", &base[..pos], &base[pos..]);
            let mut r = (pos as u16).to_le_bytes().to_vec();
            r.push(i as u8);
            r.extend(answer(&text));
            table.push_str(&hex(&r));
            records += 1;
            if records == CHUNK {
                emit(tag, base.as_bytes(), format!("return {check}(s:,ins: b\"{}\",t: b\"{table}\",records: {records})", hex(&ins)));
                (table, records) = (String::new(), 0);
            }
        }
    }
    if records > 0 {
        emit(tag, base.as_bytes(), format!("return {check}(s:,ins: b\"{}\",t: b\"{table}\",records: {records})", hex(&ins)));
    }
}

fn span_of(base: &str, part: &str) -> (u16, u16) {
    let start = part.as_ptr() as usize - base.as_ptr() as usize;
    (start as u16, (start + part.len()) as u16)
}

fn text_tables() {
    let elem = "      E: application ";
    let key = "extractNativeLibs(0x010104ea)";
    let tree = fixtures::manifest_tree("false");
    let tree_snippets = [
        "\n", "\r", "\r\n", " ", "  ", "\t", "\u{3000}", "=", "x", "E: ", "A: ",
        "\n      E: application (line=9)",
        "\n        A: http://schemas.android.com/apk/res/android:extractNativeLibs(0x010104ea)=true",
        "\n      A: http://schemas.android.com/apk/res/android:extractNativeLibs(0x010104ea)=no",
        "\n        A: http://schemas.android.com/apk/res/android:extractNativeLibs(0x010104ea)",
        "\n        A: http://schemas.android.com/apk/res/android:other=1",
    ];
    insertion_table("attribute", &tree, &tree_snippets, "tv_attribute", |text| {
        let rust = attribute(text, elem, key);
        assert_eq!(rust, adapted::attribute(text, elem, key), "{text:?}");
        let extract = native_extraction(text);
        assert_eq!(extract, adapted::native_extraction(text), "{text:?}");
        let mut r = vec![extract.is_ok() as u8];
        match rust {
            None => r.push(255),
            Some(values) => {
                r.push(values.len() as u8);
                for v in values {
                    let (a, b) = span_of(text, v);
                    r.extend_from_slice(&a.to_le_bytes());
                    r.extend_from_slice(&b.to_le_bytes());
                }
            }
        }
        r
    });
    let (badge, _) = fixtures::badging(31).unwrap();
    let badge_snippets = [
        "\n", "\r", "\r\n", " ", "'", "x", "1",
        "\napplication-debuggable", "\napplication-debuggable\r", "application-debuggable\n",
        "\npackage: name='com.exact.hello'", "\nminSdkVersion:'31'", "\ntargetSdkVersion:'36'",
        "\nlaunchable-activity: name='com.exact.hello.MainActivity'", "\nminSdkVersion:31",
    ];
    insertion_table("badge", &badge, &badge_snippets, "tv_launch", |text| {
        let package = "com.exact.hello";
        let activity = "com.exact.hello.MainActivity";
        let rust = launchable(text, package, 31, 36, activity);
        assert_eq!(rust, adapted::launchable(text, package, 31, 36, activity), "{text:?}");
        let code = match rust {
            Ok(()) => 0,
            Err(e) if e.starts_with("package must") => 1,
            Err(e) if e.starts_with("minSdk must") => 2,
            Err(e) if e.starts_with("targetSdk must") => 3,
            Err(e) if e.starts_with("launchable Activity must") => 4,
            Err(e) if e.starts_with("release APK is debuggable") => 5,
            Err(e) => panic!("{e}"),
        };
        vec![code]
    });
    let report = "Verifies\nVerified using v1 scheme (JAR signing): false\nVerified using v2 scheme (APK Signature Scheme v2): true\nVerified using v3 scheme (APK Signature Scheme v3): false\nNumber of signers: 1\n";
    let report_snippets = ["\n", "\r", "\r\n", " ", "x", ": true", ": false", "\nVerified using v3.1 scheme: true", "\nVerified using v4 scheme: true", "Verified using v3 scheme"];
    insertion_table("scheme", report, &report_snippets, "tv_scheme", |text| {
        let ok = signature_scheme(text);
        assert_eq!(ok, adapted::signed_scheme(text), "{text:?}");
        vec![ok as u8]
    });
}
