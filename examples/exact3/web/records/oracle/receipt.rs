use super::*;
use serde_json::{json, Value};

pub(crate) fn vectors(cases: &mut Vec<Value>) {
    web_records_visitors();
    for stamp in [
        (0, 0, 0, 0),
        (1, 15, 16, 255),
        (u64::MAX, 123, -1, i64::MIN),
    ] {
        cases.push(json!(["sidecar", stamp, sidecar(Path::new("x"), stamp)]));
    }
    let (_temp, request) =
        crate::regressions_tests::fixture("component App\n  view\n    text \"Hello\"\n");
    let plan = contract::compile_path(&request.app.join("app.contract")).unwrap();
    let plan = crate::plan::Plan::new(&plan);
    let out = &request.out;
    fs::create_dir(out).unwrap();
    let stamp = directory(out).unwrap();
    let path = sidecar(out, stamp);
    let toolchain = "tool";
    let inputs = BTreeMap::from([
        ("alpha".into(), b"a\nold".to_vec()),
        ("b".into(), vec![255]),
        ("empty".into(), vec![]),
        ("removed".into(), b"old".to_vec()),
    ]);
    let mut previous = Receipt::new(
        &Recording {
            toolchain,
            previous: None,
        },
        "k1",
        request.app.canonicalize().unwrap(),
        inputs.clone(),
        &Default::default(),
        None,
        &plan,
        vec![],
    )
    .unwrap();
    let mut first = serde_json::to_value(&previous).unwrap();
    first["app"] = json!("app");
    cases.push(json!(["inputs", inputs, null, null, first]));
    previous.build.target = out.canonicalize().unwrap().to_str().unwrap().into();
    previous.directory = stamp;
    fs::write(&path, serde_json::to_vec(&previous).unwrap()).unwrap();
    for wasm in [None, Some("sum")] {
        let new_inputs = BTreeMap::from([
            ("alpha".into(), b"a\nnew".to_vec()),
            ("b".into(), vec![255]),
            ("a".into(), vec![0xff, 0]),
            ("new".into(), vec![]),
        ]);
        let next = Receipt::new(
            &Recording {
                toolchain,
                previous: Some(out),
            },
            "k2",
            request.app.canonicalize().unwrap(),
            new_inputs.clone(),
            &Default::default(),
            wasm,
            &plan,
            vec!["/one".into(), "/two".into()],
        )
        .unwrap();
        let mut actual = serde_json::to_value(next).unwrap();
        actual["app"] = json!("app");
        cases.push(json!(["inputs", new_inputs, first, wasm, actual]));
    }
    for variant in 0..36 {
        let mut obj = serde_json::to_value(&previous).unwrap();
        match variant {
            1 => obj["toolchain"] = json!("old"),
            2 => obj["app"] = json!("other"),
            3 => obj["directory"] = json!([1, 2, 3, 4]),
            4 => obj["build"]["target"] = json!("other"),
            5 => obj["build"]["steps"] = json!([]),
            6 => obj["build"]["steps"][0]["status"] = json!("reused"),
            7 => obj["build"]["steps"][0]["name"] = json!("wrong"),
            8 => obj["build"]["steps"][0]["status"] = json!("other"),
            9 => obj["extra"] = json!(true),
            10 => obj["inputs"]["b"] = json!({"bad":"x"}),
            11 => obj["toolchain"] = json!(null),
            12 => obj["build"]["steps"][0]["inputs"] = json!([{"file":"hello","range":[1,2,3]}]),
            13 => obj["enumerated_urls"] = json!([false]),
            14 => obj["build"]["key"] = json!(123),
            15 => obj["build"]["steps"][0]["inputs"] = json!([{"file":"hello"}]),
            16 => obj["build"]["steps"][0]["inputs"] = json!([{"file":"hello","range":null}]),
            17 => {
                obj["build"]["steps"][0]["inputs"] = json!([{"file":"hello","range":[1,2,3,4,5]}])
            }
            18 => obj["build"]["steps"][0]["reason"] = json!("reason"),
            19 => obj["inputs"] = json!([]),
            20 => obj["inputs"]["b"] = json!({"text":"x","binary":"y"}),
            21 => obj["app_data_wasm_sha256"] = json!("abc"),
            22 => obj["enumerated_urls"] = json!(["/one"]),
            23 => obj["directory"] = json!([1, 2, 3, 4, 5]),
            24 => obj["directory"] = json!([1, 2, u64::MAX, 4]),
            25..=28 => {
                let i = variant - 25;
                obj["directory"][i] = json!(if obj["directory"][i] == json!(7) {
                    8
                } else {
                    7
                });
            }
            29 => obj["app_data_wasm_sha256"] = json!(null),
            30 => obj["build"]["steps"][0]["inputs"] = json!([{"file":"hello","range":[1,2,3,4]}]),
            31 => {
                obj["build"]["publication"] = json!({"selection":{"k":"v"},"cache_key":"abc","executable_bytes":123,"bundle_bytes":4,"open_reused":false,"reinstalled":true,"plan_replaced_in_place":{"file":"a","range":[1,2,3,4]},"live_plan_revision":7})
            }
            32 => {
                obj["build"]["publication"] =
                    json!({"selection":{},"cache_key":"","executable_bytes":0,"bundle_bytes":0})
            }
            33 => obj["build"]["publication"] = json!({}),
            34 => obj["build"]["steps"][0]["elapsed_ms"] = json!(999),
            35 => obj["build"]["publication"] = json!(false),
            _ => {}
        }
        fs::write(&path, serde_json::to_vec(&obj).unwrap()).unwrap();
        let result = why(out, Some(&request.app), toolchain);
        if variant != 2 {
            obj["app"] = json!("app");
        }
        if (25..=28).contains(&variant) {
            obj["directory"] = json!([0, 1, -1, 2]);
            obj["directory"][variant - 25] = json!(7);
        } else if !matches!(variant, 3 | 23 | 24) {
            obj["directory"] = json!([0, 1, -1, 2]);
        }
        if variant != 4 {
            obj["build"]["target"] = json!("dest");
        }
        let mut expected = match result {
            Ok(value) => serde_json::to_value(value).unwrap(),
            Err(message) => json!(message),
        };
        if expected.is_object() {
            expected["target"] = json!("dest");
        }
        cases.push(json!(["receipt", obj, expected]));
    }
    fs::write(&path, b"{").unwrap();
    cases.push(json!([
        "receipt",
        null,
        why(out, None, toolchain).unwrap_err()
    ]));
    fs::remove_file(&path).unwrap();
    cases.push(json!(["missing", why(out, None, toolchain).unwrap_err()]));
    // The pinned struct visitor accepts positional receipts. Use real
    // file identities for the query, then normalize the volatile fields.
    for count in 4..=8 {
        let mut seq = vec![
            json!("tool"),
            json!(request.app.canonicalize().unwrap()),
            json!(stamp),
            json!({"target":out.canonicalize().unwrap(),"key":"k","previous_key":null,
                   "steps":[{"name":"publication","status":"rebuilt","inputs":[]}]}),
            json!({"a":{"text":"ok"}}),
            json!("sum"),
            json!(["/a", "/b"]),
            json!(false),
        ];
        seq.truncate(count);
        fs::write(&path, serde_json::to_vec(&seq).unwrap()).unwrap();
        let mut answer = match why(out, Some(&request.app), toolchain) {
            Ok(build) => serde_json::to_value(build).unwrap(),
            Err(msg) => json!(msg),
        };
        seq[1] = json!("app");
        seq[2] = json!([0, 1, -1, 2]);
        seq[3]["target"] = json!("dest");
        if answer.is_object() {
            answer["target"] = json!("dest");
        }
        cases.push(json!(["receipt", seq, answer]));
    }
    // Keep repeated names in the byte stream. Building a Value first
    // would discard the duplicate before the typed visitor sees it.
    let doc = r#"{"toolchain":"tool","app":"app","directory":[0,1,-1,2],"inputs":{},"build":{"target":"dest","key":"k","previous_key":null,"publication":null,"steps":[{"name":"publication","status":"rebuilt","reason":null,"elapsed_ms":null,"inputs":[{"file":"a","range":null}]}]}}"#;
    for field in [
        r#""previous_key":null"#,
        r#""publication":null"#,
        r#""reason":null"#,
        r#""elapsed_ms":null"#,
        r#""range":null"#,
    ] {
        let data = doc.replace(field, &format!("{field},{field}"));
        fs::write(&path, &data).unwrap();
        let err = why(out, None, toolchain).unwrap_err();
        cases.push(json!(["receipt_raw", data, err]));
    }
    fs::remove_file(path).unwrap();
}

pub(crate) fn product_cases(cases: &mut Vec<Value>) {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path();
    let path = sidecar(out, directory(out).unwrap());
    let doc = r#"{"toolchain":"tool","app":"app","directory":[0,1,-1,2],"inputs":{},"build":{"target":"dest","key":"k","steps":[{"name":"publication","status":"rebuilt","inputs":[]}],"publication":{"selection":{},"cache_key":"k","executable_bytes":1,"bundle_bytes":2,"open_reused":null,"reinstalled":false,"plan_replaced_in_place":null,"live_plan_revision":null}}}"#;
    for field in [
        r#""open_reused":null"#,
        r#""reinstalled":false"#,
        r#""plan_replaced_in_place":null"#,
        r#""live_plan_revision":null"#,
    ] {
        let data = doc.replace(field, &format!("{field},{field}"));
        fs::write(&path, &data).unwrap();
        let err = why(out, None, "tool").unwrap_err();
        cases.push(json!(["receipt_raw", data, err]));
    }
    fs::remove_file(path).unwrap();
}
