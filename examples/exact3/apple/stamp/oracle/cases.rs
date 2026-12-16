use crate::{lit, vector, wire};
use exact_apple_stamp::{classify::*, host_manifest::*, plist, stamp::*, StampError, StepEvent};
use std::io::Write;

pub fn trace(kind: &str, text: &str) {
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var("AST_TRACE").unwrap())
        .unwrap();
    writeln!(f, "{}", serde_json::to_string(&(kind, text)).unwrap()).unwrap();
}

pub fn classify(req: &ClassifyRequest<'_>) -> Result<PlanClassification, StampError> {
    let answer = exact_apple_stamp::classify::classify(req);
    let app = std::fs::read_to_string(req.app_dir.join("app.json")).unwrap_or_default();
    let source = std::fs::read(req.app_dir.join("app.contract")).unwrap_or_default();
    let input = (
        req.sdk,
        req.development_host.is_some(),
        app,
        sha256_hex(&source),
    );
    trace(
        "classify",
        &serde_json::to_string(&(&input, answer.as_ref().map_err(|err| err.code)))
            .unwrap()
            .replace(&*req.app_dir.to_string_lossy(), "$APP"),
    );
    if let Ok(c) = &answer {
        for reason in &c.native_reasons {
            if reason.path.as_deref() != Some("app.json") {
                continue;
            }
            let Some(pointer) = reason.key.as_deref() else {
                continue;
            };
            let tag = match reason.kind.as_str() {
                "unknown_manifest_key" => 1,
                "raw_plist_or_entitlements_refused" => 2,
                "manifest_native_binary" if pointer == "/link" => 7,
                "manifest_native_binary" => 3,
                "ota_store_requires_native_binary" => 4,
                "ibex_runtime_unlinked" => 5,
                "sqlite_unlinked" => 6,
                _ => continue,
            };
            let obj: serde_json::Value = serde_json::from_str(&input.2).unwrap();
            let scope = if pointer.starts_with("/host/ios/") {
                3
            } else if pointer.starts_with("/host/") {
                2
            } else if pointer.starts_with("/app/") {
                1
            } else {
                0
            };
            let key = pointer.rsplit('/').next().unwrap();
            let value = match tag {
                4 => obj.pointer(pointer).unwrap().as_str().unwrap().to_owned(),
                7 => obj.pointer(pointer).unwrap().to_string(),
                _ => String::new(),
            };
            for (part, text) in [reason.kind.as_str(), &reason.detail, pointer]
                .into_iter()
                .enumerate()
            {
                vector("classify",format!("ast_reason_match(tag: {tag},scope: {scope},part: {part},key: {},value: {},expected: {})",lit(key),lit(&value),lit(text)));
            }
        }
        vector(
            "classify",
            format!(
                "ast_classify(dev: {}, reasons: {})=={}",
                req.development_host.is_some(),
                c.native_reasons.len(),
                c.stampable
            ),
        );
    }
    answer
}
pub fn stamp(req: &StampRequest<'_>, f: impl FnMut(StepEvent)) -> Result<StampResult, StampError> {
    observe(req, f, None, true)
}
pub fn stamp_with_signer(
    req: &StampRequest<'_>,
    f: impl FnMut(StepEvent),
    signer: Option<&SignBundle<'_>>,
) -> Result<StampResult, StampError> {
    observe(req, f, signer, false)
}
fn observe(
    req: &StampRequest<'_>,
    mut f: impl FnMut(StepEvent),
    signer: Option<&SignBundle<'_>>,
    plain: bool,
) -> Result<StampResult, StampError> {
    let mut events = vec![];
    let mut on = |ev: StepEvent| {
        events.push((
            ev.step.clone(),
            ev.phase,
            ev.status,
            ev.elapsed_ms.is_some(),
        ));
        f(ev);
    };
    let r = if plain {
        exact_apple_stamp::stamp::stamp(req, &mut on)
    } else {
        exact_apple_stamp::stamp::stamp_with_signer(req, &mut on, signer)
    };
    if let Ok(stamped) = &r {
        let signed = events.iter().any(|e| e.0 == "signing");
        let state = if signed { 5 } else { 6 };
        vector(
            "stamp",
            format!(
                "ast_step(state: 4,ok: true,signer: {})=={state}",
                signer.is_some()
            ),
        );
        let name = stamped.bundle_path.file_name().unwrap().as_encoded_bytes();
        vector(
            "publication",
            format!(
                "ast_prior(bundle: {},cohort: {})",
                lit(name),
                stamped.bundle_path.join("exact-cohort.json").is_file()
            ),
        );
        let mut entries = std::fs::read_dir(req.out_dir)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect::<Vec<_>>();
        entries.sort();
        for e in entries {
            vector(
                "publication",
                format!(
                    "ast_owned(name: {},bundle: {})",
                    lit(e.as_encoded_bytes()),
                    lit(name)
                ),
            );
        }
    }
    let published = std::fs::read(req.out_dir.join("product.json")).ok();
    let input = (
        req.sdk,
        req.expected_commit,
        req.allow_unpinned_host_pack,
        signer.is_some(),
        req.bundle_id_override,
        req.version_override,
        req.build_number_override,
    );
    let result = r
        .as_ref()
        .map(|x| (&x.product, &x.cohort))
        .map_err(|e| e.code);
    let old = published
        .as_deref()
        .map(|s| std::str::from_utf8(s).unwrap());
    trace(
        "stamp",
        &serde_json::to_string(&(input, &events, result, old))
            .unwrap()
            .replace(&*req.out_dir.to_string_lossy(), "$OUT"),
    );
    r
}
pub fn render_info_plist(o: &plist::PlistOptions) -> String {
    let xml = plist::render_info_plist(o);
    let (data, flags) = wire::info(o);
    vector(
        "info",
        format!(
            "ast_info_matches(data: {}, family: {}, flags: {flags}, expected: {})",
            lit(data),
            lit(&o.device_family),
            lit(&xml)
        ),
    );
    xml
}
pub fn minimum_os(m: &contract::Manifest, floor: Option<&str>) -> Result<String, StampError> {
    let r = plist::minimum_os(m, floor);
    let v = m.json.pointer("/host/ios/minimumOS");
    let kind = match v {
        None => 0,
        Some(v) if v.is_string() => 1,
        _ => 2,
    };
    let code = match &r {
        Ok(_) if kind == 1 => 1,
        Ok(_) if floor.is_some() => 2,
        Ok(_) => 3,
        Err(e) if e.code == "stamp.minimum-os-too-low" => 6,
        Err(_) if kind == 2 => 4,
        Err(_) => 5,
    };
    let s = v.and_then(|v| v.as_str()).unwrap_or_default();
    vector(
        "plist",
        format!(
            "ast_minimum(kind: {kind}, requested: {}, has_floor: {}, floor: {})=={code}",
            lit(s),
            floor.is_some(),
            lit(floor.unwrap_or_default())
        ),
    );
    r
}
pub fn gesture(p: &exact_plan::Plan) -> bool {
    let (n, e, b) = wire::gesture(p);
    let got = exact_apple_stamp::gesture::needs_gesture_bridge(p);
    vector(
        "gesture",
        format!(
            "ast_bridge(nodes: {}, events: {}, bindings: {})=={got}",
            lit(n),
            lit(e),
            lit(b)
        ),
    );
    got
}
pub fn needed(p: &exact_plan::Plan) -> bool {
    let yes = exact_apple_stamp::vectors::needed(p);
    let nodes: Vec<_> = p.nodes.iter().map(|n| n.node_type).collect();
    let mut templates = vec![];
    for (r, (sf, name, d, _)) in p.icons.iter().zip(wire::icons(p)) {
        let rule = exact_plan_kernel_helpers::bridge::icon_of(p, r)
            .filter(|i| i.apple_template().is_some())
            .map_or(0, |i| 1 + u8::from(i.even_odd));
        vector(
            "vectors",
            format!(
                "ast_icon(sf: {},svg: {},path: {})=={rule}",
                lit(sf),
                lit(name),
                lit(d)
            ),
        );
        templates.push(rule);
    }
    vector(
        "vectors",
        format!(
            "ast_needed(nodes: {},templates: {})=={yes}",
            lit(nodes),
            lit(templates)
        ),
    );
    trace("needed", &format!("{yes}"));
    yes
}
pub fn bake(p: &exact_plan::Plan) -> Result<Vec<u8>, String> {
    let r = exact_apple_stamp::vectors::bake(p);
    if let Ok(expected) = &r {
        let mut records = std::collections::BTreeMap::new();
        for icon in p
            .icons
            .iter()
            .filter_map(|r| exact_plan_kernel_helpers::bridge::icon_of(p, r))
        {
            if let Some(name) = icon.apple_template() {
                records.insert(name, icon);
            }
        }
        let mut pairs = vec![];
        for (name, i) in records {
            let rec = observe_template(i.view_box, i.path, i.even_odd).unwrap();
            frame(&mut pairs, name.as_bytes());
            frame(&mut pairs, &exact_vector::record::try_encode(&rec).unwrap());
        }
        vector(
            "vectors",
            format!(
                "ast_bake_matches(sites: {},data: {},status: 0,expected: {})",
                lit(exact_vector::bake(p).unwrap()),
                lit(wire::candidates(p)),
                lit(expected)
            ),
        );
        vector(
            "vectors",
            format!(
                "ast_catalogue_matches(sites: {},pairs: {},expected: {})",
                lit(exact_vector::bake(p).unwrap()),
                lit(pairs),
                lit(expected)
            ),
        );
    }
    trace("bake", &format!("{r:?}"));
    r
}

pub fn path_vectors() {
    use exact_apple_stamp::fs_confined::*;
    for s in [
        "",
        "/",
        "//x",
        "./",
        "..",
        "../a",
        "x/../y",
        "x/./y",
        "x//y",
        "assets/fonts",
        "assets/fonts/Local.ttf",
        "a//",
        "/...",
        "a/..",
        "...",
        "a/.",
        "a",
        "abc/def",
        "./foo/./bar",
        "b\\c",
        "🚀/é",
        "a\0b",
        "A/..x/..a",
    ] {
        let (n, out) = match clean_relative(s) {
            Ok(p) => (p.as_os_str().len() as i64, p.to_str().unwrap().to_owned()),
            Err(e) => (
                match e.code {
                    "stamp.invalid-path" => -2,
                    "stamp.path-escape" => -1,
                    _ => panic!(),
                },
                String::new(),
            ),
        };
        vector(
            "fs_confined",
            format!(
                "ast_clean_matches(s: {},n: {n},expected: {})",
                lit(s),
                lit(out)
            ),
        );
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("f");
    for executable in [true, false] {
        write_file_mode(&path, b"abc", executable).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = path.metadata().unwrap().permissions().mode() & 511;
            vector(
                "fs_confined",
                format!("ast_write(link: false,executable: {executable})=={mode}"),
            );
        }
    }
    for (p, reg) in [(&*path, true), (dir.path(), false)] {
        let r = read_no_follow(p).err().map_or(0, |e| match e.code {
            "stamp.not-file" => 2,
            _ => panic!(),
        });
        vector(
            "fs_confined",
            format!("ast_read(link: false,regular: {reg})=={r}"),
        );
    }
    let mut m = HostPackManifest::default_for(exact_apple_stamp::SdkTarget::Device);
    for i in 0..6 {
        let mut test = m.clone();
        match i {
            1 => test.schema_version = 2,
            2 => test.plan_format_version += 1,
            3 => test.plan_format_contract.core_digest.clear(),
            4 => test.kernel_schema_digest.clear(),
            5 => test.hosts.clear(),
            _ => (),
        }
        let code = test
            .validate_schema_and_abi()
            .err()
            .map_or(0, |e| match e.code {
                "stamp.manifest-version" => 1,
                "stamp.manifest-invalid" => 5,
                "stamp.abi-mismatch" if e.message.starts_with("plan_format_version") => 2,
                "stamp.abi-mismatch" if e.message.starts_with("plan_format_contract") => 3,
                "stamp.abi-mismatch" => 4,
                _ => panic!(),
            });
        vector("host_manifest",format!("ast_validate(schema: {},version: {},expected: {},contract_ok: {},kernel: {},wanted: {},empty: {})=={code}",test.schema_version,test.plan_format_version,exact_plan::FORMAT_VERSION,test.plan_format_contract==m.plan_format_contract,lit(test.kernel_schema_digest),lit(&m.kernel_schema_digest),test.hosts.is_empty()));
    }
    for (flavor, style, engine, digest) in [
        (
            "development",
            "web",
            "core",
            exact_apple_stamp::manifest_impact::CORE_ADMISSION_DIGEST,
        ),
        ("release", "bad", "core", ""),
        ("development", "bad", "core", ""),
        ("development", "ios", "core", ""),
        ("development", "web", "interim", ""),
    ] {
        let h = &mut m.hosts[0];
        h.flavor = flavor.into();
        h.style_column = style.into();
        h.engine = engine.into();
        h.core_admission_digest = Some(digest.into());
        let code = m
            .validate_schema_and_abi()
            .err()
            .map_or(0, |e| match e.code {
                "stamp.invalid-host-flavor" => 1,
                "stamp.invalid-style-column" => 2,
                "stamp.abi-mismatch" => 3,
                _ => panic!(),
            });
        vector(
            "host_manifest",
            format!(
                "ast_template(flavor: {},column: {},engine: {},digest: {})=={code}",
                lit(flavor),
                lit(style),
                lit(engine),
                lit(digest)
            ),
        );
    }
    let p = contract::compile("component App:\n  view:\n    text \"hello\"\n").unwrap();
    let mask = p.populated_tables_mask();
    for s in [
        "",
        "+",
        "f",
        "0xff",
        "z",
        "0",
        "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
        "+FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
        "100000000000000000000000000000000",
        "0FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF",
        "0000ff",
        "1",
        "10",
    ] {
        let mut c = PlanFormatContract::current();
        c.admitted_tables_mask = s.into();
        let code = c.admits_plan(&p).err().map_or(-1, |e| {
            if e.message.starts_with("invalid") {
                -2
            } else {
                e.message
                    .split("(id ")
                    .nth(1)
                    .unwrap()
                    .trim_end_matches(')')
                    .parse::<i64>()
                    .unwrap()
            }
        });
        vector(
            "host_manifest",
            format!(
                "ast_admit(mask: {},low: {},high: {})=={code}",
                lit(s),
                mask as u64,
                (mask >> 64) as u64
            ),
        );
    }
}

pub fn privacy_vectors() {
    let api = |cat: &str, reasons: &[&str]| RequiredPrivacyApi {
        category: cat.into(),
        reasons: reasons.iter().map(|s| s.to_string()).collect(),
    };
    let host = vec![
        api("Z\"&", &["2", "<", "1", "<"]),
        api(
            "NSPrivacyAccessedAPICategoryFileTimestamp",
            &["X", "C617.1"],
        ),
        api("", &[]),
        api("Z\"&", &["1", "a", ""]),
    ];
    for g in [
        vec![],
        vec!["storage.persist"],
        vec!["auth."],
        vec!["secret.keep", "fs.a", "secret.keep"],
        vec!["storage", "net.fetch x"],
    ] {
        for h in [&[][..], &host[..]] {
            vector(
                "privacy",
                format!(
                    "ast_privacy_matches(data: {},expected: {})",
                    lit(wire::privacy(&g, h)),
                    lit(plist::render_privacy_manifest(&g, h))
                ),
            );
        }
    }
    let p = contract::compile("component App:\n  view:\n    text \"hello\"\n").unwrap();
    let (d, slots, c) = wire::grants(&p);
    let mut expected = vec![];
    for g in plist::derive_plan_grants(&p) {
        frame(&mut expected, g.as_bytes());
    }
    vector(
        "privacy",
        format!(
            "ast_grants_match(data: {},slots: {},c: {},expected: {})",
            lit(d),
            lit(slots),
            c,
            lit(expected)
        ),
    );
}

pub fn observe_template(
    bounds: &str,
    d: &str,
    even: bool,
) -> Result<exact_vector::record::Record, String> {
    let answer = exact_vector::lower::template(bounds, d, even);
    let bytes = answer
        .as_ref()
        .map(|r| exact_vector::record::try_encode(r).unwrap())
        .unwrap_or_else(|e| e.as_bytes().to_vec());
    vector(
        "vectors",
        format!(
            "ast_shape_matches(bounds: {},paths: {},even: {},ok: {},expected: {})",
            lit(bounds),
            lit(d),
            even,
            answer.is_ok(),
            lit(bytes)
        ),
    );
    answer
}

fn frame(d: &mut Vec<u8>, s: &[u8]) {
    d.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    d.extend(s);
}

pub fn directory_cases() {
    use exact_apple_stamp::fs_confined::*;
    use std::fs;
    use std::os::unix::{
        ffi::OsStrExt,
        fs::{symlink, PermissionsExt},
    };
    use std::path::Path;
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    // Some filesystems reject non-UTF-8 names on creation. Always test
    // the stable collision after slash normalization in the shared trace.
    fn accepted(result: std::io::Result<()>) -> bool {
        match result {
            Ok(()) => true,
            Err(e) if e.raw_os_error() == Some(libc::EILSEQ) => false,
            Err(e) => panic!("creating raw filename: {e}"),
        }
    }
    assert!(!accepted(Err(std::io::Error::from_raw_os_error(
        libc::EILSEQ
    ))));
    let raw = root.join("raw");
    fs::create_dir(&raw).unwrap();
    if accepted(fs::write(
        raw.join(std::ffi::OsStr::from_bytes(b"\xff")),
        [0; 5],
    )) {
        fs::write(raw.join(std::ffi::OsStr::from_bytes(b"\xfe")), [0; 6]).unwrap();
        let copied = root.join("copied");
        copy_dir_confined(&raw, &copied, true).unwrap();
        for dir in [raw, copied] {
            assert_eq!(
                dir_bytes(&dir).unwrap(),
                (11, vec![("�".into(), 6), ("�".into(), 5)])
            );
        }
        println!("RAW_NAMES\tpassed");
    } else {
        println!("RAW_NAMES\tskipped EILSEQ");
    }
    let src = root.join("source");
    let dst = root.join("dest");
    for (i, name) in [
        b"z".as_slice(),
        b"b/3",
        b"b/2",
        b"a\\b",
        b"w\\n",
        b"w/n",
        b"b-",
    ]
    .iter()
    .enumerate()
    {
        write_file_mode(
            &src.join(std::ffi::OsStr::from_bytes(name)),
            &vec![0; i + 1],
            i % 2 == 1,
        )
        .unwrap();
    }
    copy_dir_confined(&src, &dst, true).unwrap();
    let (n, list) = dir_bytes(&dst).unwrap();
    assert_eq!(n, 28);
    trace("walk", &format!("{list:?}"));
    assert_eq!(
        fs::metadata(dst.join("b/3")).unwrap().permissions().mode() & 511,
        493
    );
    fs::write(src.join("_CodeSignature"), b"").unwrap();
    let check = |code: u32, err: StampError| {
        let msg = err.message.replace(root.to_str().unwrap(), "$ROOT");
        let path = msg.split(char::from(96)).rev().nth(1).unwrap();
        trace("fs_error", &format!("{} {msg}", err.code));
        vector(
            "fs_confined",
            format!(
                "ast_message_match(code: {code},path: {},expected: {})",
                lit(path),
                lit(msg.as_bytes())
            ),
        );
    };
    check(96, copy_dir_confined(&src, &dst, true).unwrap_err());
    copy_dir_confined(&src, &dst, false).unwrap();
    symlink("b", src.join("link")).unwrap();
    check(91, copy_dir_confined(&src, &dst, false).unwrap_err());
    check(91, join_confined(&src, Path::new("link/..")).unwrap_err());
    check(91, read_no_follow(&src.join("link")).unwrap_err());
    check(92, read_no_follow(&src).unwrap_err());
    check(
        93,
        write_file_mode(&src.join("link"), b"", false).unwrap_err(),
    );
    check(
        95,
        copy_dir_confined(&src.join("link"), &dst, false).unwrap_err(),
    );
    check(97, join_confined(&src, Path::new("b/..")).unwrap_err());
    check(98, clean_relative("/a").unwrap_err());
    check(99, clean_relative("./").unwrap_err());
    assert_eq!(dir_bytes(&src).unwrap().0, n);
    let missing = src.join("missing");
    let e = read_no_follow(&missing).unwrap_err();
    assert_eq!(e.code, "stamp.io");
    assert!(e.message.starts_with("stat "));
    let e = write_file_mode(&src.join("z/a"), b"", false).unwrap_err();
    assert_eq!(e.code, "stamp.io");
    assert!(e.message.starts_with("mkdir "));
}

pub fn drawings(plan: &exact_plan::Plan) {
    let (records, rejected) = wire::drawings(plan);
    let words: Vec<u8> = records.into_iter().flat_map(u32::to_le_bytes).collect();
    let (status, answer) = match exact_vector::bake(plan) {
        Ok(v) => (0, v),
        Err(e) => (32, e.into_bytes()),
    };
    vector(
        "vectors",
        format!(
            "ast_draw_matches(words: {},errors: {},status: {status},expected: {})",
            lit(words),
            lit(rejected),
            lit(&answer)
        ),
    );
    let got = exact_apple_stamp::vectors::bake(plan);
    trace("svg", &format!("{got:?}"));
}
