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
        "        A: http://schemas.android.com/apk/res/android:extractNativeLibs(0x010104ea)=x\n",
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

fn forbidden_code(s: &str, result: Result<()>) -> Vec<u8> {
    let (code, a, b) = match result {
        Ok(()) => (0u8, 0u16, 0u16),
        Err(e) if e.contains("is empty") => (1, 0, 0),
        Err(e) => {
            let line = s.lines().find(|l| e.contains(&format!("symbol {l};"))).unwrap();
            let (a, b) = span_of(s, line);
            (2, a, b)
        }
    };
    let mut r = vec![code];
    r.extend_from_slice(&a.to_le_bytes());
    r.extend_from_slice(&b.to_le_bytes());
    r
}

fn symbol_tables() {
    let source = include_str!(env!("AT_VERIFY"));
    let names: Vec<_> = source
        .lines()
        .filter_map(|line| line.trim().strip_prefix("\"Java_").map(|s| format!("Java_{}", s.trim_end_matches("\","))))
        .collect();
    let core = names[19..].join("\n");
    let listing = "0000000000001000 T Java_exact_android_DynamicPaletteNative_setDynamicPalette\n                 U malloc\n0000000000002000 T exact_session::run\n";
    let snippets = [
        "\n", "\r", "\r\n", " ", "\t", "\u{3000}", "\u{85}", "\u{200b}", "x", "\u{212a}", "\u{130}",
        "DEV_DRIVER", "naga::", "\nJava_dev_exact_core_ExactJni_appCreate", &names[0],
        "\n1 T Java_exact_android_DynamicPaletteNative_setDynamicPalette",
        "\n0 w Java_exact_android_DynamicPaletteNative_unused", " T ",
    ];
    for base in [core.as_str(), listing] {
        symbol_table(base, &snippets);
    }
}

fn symbol_table(base: &str, snippets: &[&str]) {
    insertion_table("symbols", base, snippets, "tv_symbols", symbol_record);
}

fn symbol_record(s: &str) -> Vec<u8> {
    let mut r = Vec::new();
    for expected in [false, true] {
        let result = check_dynamic_colour_symbols(expected, s);
        assert_eq!(result, adapted::check_dynamic_colour_symbols(expected, s), "{s:?}");
        let status = result
            .err()
            .map(|e| ["zero parseable", "missing exported", "leaked"].iter().position(|p| e.contains(p)).unwrap() + 1)
            .unwrap_or(0);
        r.push(status as u8);
    }
    let driver = no_driver(s);
    assert_eq!(driver, adapted::no_driver(s), "{s:?}");
    r.extend(forbidden_code(s, driver));
    let naga = no_naga_symbols(s);
    assert_eq!(naga, adapted::no_naga_symbols(s), "{s:?}");
    r.extend(forbidden_code(s, naga));
    for delivery in [false, true] {
        let rust = exports(s, delivery);
        assert_eq!(rust, adapted::exports(s, delivery), "{s:?}");
        r.push(rust.is_ok() as u8);
    }
    r.extend(export_list(s));
    r
}

// Export lists out of order: every permutation of small token sets that
// share prefixes or repeat, and the JNI names reversed and rotated. Each
// record is the text (u16 length, bytes) and its symbols record.
fn sort_tables() {
    fn permute(items: &mut Vec<&'static str>, k: usize, out: &mut Vec<String>) {
        if k == items.len() {
            out.push(items.join("\n"));
            return;
        }
        for i in k..items.len() {
            items.swap(k, i);
            permute(items, k + 1, out);
            items.swap(k, i);
        }
    }
    let mut texts = Vec::new();
    permute(&mut vec!["ab", "aa", "a", "abc", "b"], 0, &mut texts);
    permute(&mut vec!["a", "ab", "b", "a"], 0, &mut texts);
    permute(&mut vec!["ba", "b", "bb", "a", "ab", "aab"], 0, &mut texts);
    let letters = "abcdefghijklmnopqrstuvwxyz";
    for n in 1..=24 {
        let down: Vec<String> = letters[..n].chars().rev().map(String::from).collect();
        texts.push(down.join("\n"));
        let mixed: Vec<String> = (0..n).map(|i| letters[(i * 7) % n..(i * 7) % n + 1].to_string()).collect();
        texts.push(mixed.join(" x\n "));
    }
    let source = include_str!(env!("AT_VERIFY"));
    let names: Vec<_> = source.lines()
        .filter_map(|line| line.trim().strip_prefix("\"Java_").map(|s| format!("Java_{}", s.trim_end_matches("\","))))
        .collect();
    for set in [&names[..], &names[19..]] {
        let mut v = set.to_vec();
        v.reverse();
        texts.push(v.join("\n"));
        for shift in [1, 5, 13] {
            let mut v = set.to_vec();
            v.rotate_left(shift % set.len());
            texts.push(v.join("\n"));
        }
    }
    let mut table = String::new();
    let mut records = 0;
    for (i, text) in texts.iter().enumerate() {
        assert!(text.len() < 2048);
        let mut r = (text.len() as u16).to_le_bytes().to_vec();
        r.extend_from_slice(text.as_bytes());
        r.extend(symbol_record(text));
        table.push_str(&hex(&r));
        records += 1;
        if records == CHUNK / 4 || i + 1 == texts.len() {
            emit("symbols", b"", format!("return tv_symbol_texts(t: b\"{table}\",records: {records})"));
            (table, records) = (String::new(), 0);
        }
    }
}

// The first token of each line, sorted as Rust sorts them for the
// diagnostic. Equal tokens are interchangeable, so K's list is compared by
// the bytes each span names.
fn export_list(s: &str) -> Vec<u8> {
    let mut actual: Vec<&str> = s.lines().filter_map(|line| line.split_whitespace().next()).collect();
    actual.sort_unstable();
    assert!(actual.len() < 64);
    let mut r = vec![actual.len() as u8];
    for t in actual {
        let (a, b) = span_of(s, t);
        r.extend_from_slice(&a.to_le_bytes());
        r.extend_from_slice(&b.to_le_bytes());
    }
    r
}

const DRIVER_NEEDLES: [&str; 16] = [
    "_development::", "::development::", "read_development", "agent_driver", "agentdriver", "dev_driver",
    "devdriver", "exactdrive", "exact_runner::agent::handle", "exact_runner::runner::modules::agent::",
    "exact_session::test_driver::run", "exact_session::cli::authored_test", "exact_session::serve",
    "naga::", "4naga", "libnaga",
];

fn needle_tables() {
    let mut snippets: Vec<String> = Vec::new();
    for n in DRIVER_NEEDLES {
        snippets.push(n.to_string());
        snippets.push(n.to_ascii_uppercase());
        snippets.push(format!("x{}\n", &n[..n.len() - 1]));
        snippets.push(format!("{}\n", &n[1..]));
        snippets.push(format!("{}@[`{{", &n[..n.len() / 2]));
    }
    snippets.extend(["      ".into(), "\u{3000}\u{3000}\u{3000}".into(), "\n\n".into(), "Z".into(), "@".into(), "[".into()]);
    // A text ending in a needle's first byte: the scan's last window.
    snippets.extend(["_", ":", "r", "a", "d", "e", "n", "4", "l", "E", "N", "ex", "na"].map(String::from));
    let refs: Vec<&str> = snippets.iter().map(|s| s.as_str()).collect();
    symbol_table("0 T x\n", &refs);
}

// Decimal rendering of the SDK levels, and a scheme line that starts one
// byte into the report without a newline before it.
fn launch_number_cases() {
    let package = "com.exact.hello";
    let activity = "com.exact.hello.MainActivity";
    for (min, target) in [(0u32, 36u32), (9, 36), (10, 36), (31, 0), (999_999_999, 36), (1_000_000_000, 36),
        (4_294_967_295, 4_294_967_295), (31, 1_000_000_000), (31, 999_999_999)] {
        for (shown_min, shown_target) in [(min.to_string(), target.to_string()), (format!("0{min}"), target.to_string()),
            (min.to_string(), format!("{target}0")), ((min / 10).to_string(), target.to_string())] {
            let badge = format!("package: name='{package}' versionCode='1'\nminSdkVersion:'{shown_min}'\ntargetSdkVersion:'{shown_target}'\nlaunchable-activity: name='{activity}' label=''\n");
            let rust = launchable(&badge, package, min, target, activity);
            assert_eq!(rust, adapted::launchable(&badge, package, min, target, activity));
            let code = match rust {
                Ok(()) => 0,
                Err(e) if e.starts_with("minSdk must") => 2,
                Err(e) if e.starts_with("targetSdk must") => 3,
                Err(e) => panic!("{e}"),
            };
            emit("badge", badge.as_bytes(), format!("return at_launch(badge: s,package: b\"{package}\",activity: b\"{activity}\",minimum: {min},target: {target})=={code}"));
        }
    }
    for report in ["xVerified using v2 scheme: true", "\nVerified using v2 scheme: true", "xx\nVerified using v3 scheme: true", "x\rVerified using v2 scheme: true"] {
        let ok = signature_scheme(report);
        assert_eq!(ok, adapted::signed_scheme(report));
        emit("scheme", report.as_bytes(), format!("return at_scheme(s)=={ok}"));
    }
}

// nm lines at the edges of parse_nm_symbol_line, export sets with one name
// replaced, and WGSL text without a marker.
fn symbol_line_cases() {
    let mut lines: Vec<String> = ["0 T", "0 T ", "0 T\n", "0 T x y", "0 TT x", "g T x", " g T x", "  0 T x", "0 _ x", "0 U x", "0 u x",
        "0 v x", "0 t x", "0 ` x", "0 { x", "0 @ x", "0 [ x", "0 Z x", "0 z x", "0 A x", "0 a x", "0 ^ x", "0 W x", "0 w x", "\u{3000}0 T x",
        "0\u{3000}T\u{3000}x"].iter().map(|s| s.to_string()).collect();
    for ty in ["T", "W", "t", "D"] {
        lines.push(format!("0 {ty} Java_exact_android_DynamicPaletteNative_setDynamicPalette"));
        lines.push(format!("0 {ty} Java_exact_android_DynamicPaletteNative_setDynamicPaletteX"));
        lines.push(format!("0 {ty} Java_exact_android_DynamicPaletteNative_"));
    }
    for s in &lines {
        let mut body = "return true".to_owned();
        for expected in [false, true] {
            let result = check_dynamic_colour_symbols(expected, s);
            assert_eq!(result, adapted::check_dynamic_colour_symbols(expected, s));
            let status = result.err().map(|e| ["zero parseable", "missing exported", "leaked"].iter().position(|p| e.contains(p)).unwrap() + 1).unwrap_or(0);
            body += &format!(" and at_dynamic(s:,expected: {expected})=={status}");
        }
        emit("symbols", s.as_bytes(), body);
    }
    let source = include_str!(env!("AT_VERIFY"));
    let names: Vec<_> = source.lines()
        .filter_map(|line| line.trim().strip_prefix("\"Java_").map(|s| format!("Java_{}", s.trim_end_matches("\","))))
        .collect();
    for skip in 0..=names.len() {
        let mut set = names.clone();
        if skip < names.len() {
            set[skip] = "x".into();
        }
        let text = set.join("\n");
        for delivery in [false, true] {
            let ok = exports(&text, delivery).is_ok();
            assert_eq!(exports(&text, delivery), adapted::exports(&text, delivery));
            emit("exports", text.as_bytes(), format!("return at_exports(s:,delivery: {delivery})=={ok}"));
        }
    }
    for text in ["", "clean", "@verte", "fn vs_mai", "@group", "lit_payloads"] {
        let ok = no_wgsl_payload(text.as_bytes()).is_ok();
        assert!(ok);
        assert_eq!(adapted::shader_marker(text.as_bytes()), 0);
        emit("marker", text.as_bytes(), "return at_wgsl(s)==0".into());
    }
}

// apksigner certificate listings with one snippet inserted at every offset.
fn signer_table() {
    let base = "Signer #1 certificate DN: CN=Exact\nSigner #1 certificate SHA-256 digest: 0a1b2c\nSigner #1 certificate SHA-1 digest: ffee\n";
    let snippets = [
        "\n", " ", "  ", "\t", "\r", "\u{3000}", "Signer", "x", "certificate SHA-256 digest: ", ":", "0",
        "Signer #2 certificate SHA-256 digest: 0a1b2c\n", "Signer #2 certificate SHA-256 digest: 0a1b2d\n",
        "certificate SHA-256 digest: zz\n", "\nSigner certificate SHA-256 digest:  q  ",
    ];
    insertion_table("text", base, &snippets, "tv_signer", |s| {
        let rust = signer(s);
        assert_eq!(rust, adapted::signer(s), "{s:?}");
        match rust {
            Ok(d) => [&[1, d.len() as u8][..], d.as_bytes()].concat(),
            Err(_) => vec![0],
        }
    });
}
