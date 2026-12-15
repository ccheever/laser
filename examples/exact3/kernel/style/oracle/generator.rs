// Use the same generator modules as build.rs to record held-out row combinations.
#![allow(dead_code)]
use serde::Deserialize;
use std::fmt::Write as _;

include!("../../schema/build/schema_types.rs");
include!("../build/codec.rs");
include!("../build/rare.rs");
include!("../build/validate.rs");
include!("schema_input.inc");
include!("codec_tag.inc");
include!("default_input.inc");
include!("storage_input.inc");
include!("driver_input.inc");
include!("driver.inc");
include!("raw.inc");
include!("../build/cold.rs");

fn emit(schema: &Schema) {
    let mut out = String::new();
    write_validate_domain(&mut out, schema);
    record(schema, &out, false);
}

fn record(schema: &Schema, out: &str, refused: bool) {
    let input = ks_schema_rows(schema);
    let mut bytes = Vec::new();
    bytes.extend((input.len() as u32).to_le_bytes());
    bytes.extend((out.len() as u32).to_le_bytes());
    bytes.push(u8::from(refused));
    bytes.extend(input);
    bytes.extend(out.as_bytes());
    vector("validate", &bytes);
}

fn vector(group: &str, bytes: &[u8]) {
    print!("{group} ");
    for byte in bytes {
        print!("{byte:02x}");
    }
    println!();
}

fn main() {
    let mut data: Schema = serde_json::from_str(include_str!("../../tables/schema.json")).unwrap();
    if std::env::args().nth(1).as_deref() == Some("--bad-keywords") {
        driver_errors(true);
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--bad-storage") {
        storage_errors(Some(std::env::args().nth(2).unwrap().parse().unwrap()));
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--bad-default") {
        default_cases(
            &data,
            Some(std::env::args().nth(2).unwrap().parse().unwrap()),
        );
        return;
    }
    if let Some(codec) = std::env::args().nth(1) {
        data.styles.truncate(3);
        data.styles[2].codec = codec;
        std::panic::set_hook(Box::new(|info| {
            if let Some(message) = info.payload().downcast_ref::<String>() {
                eprint!("{message}");
                std::process::exit(86);
            }
        }));
        emit(&data);
        return;
    }
    input_cases();
    driver_errors(false);
    for field in [
        "grid_auto_flow",
        "grid_template_columns",
        "grid_template_rows",
        "grid_column",
        "grid_row",
        "justify_items",
    ] {
        let mut schema: Schema =
            serde_json::from_str(include_str!("../../tables/schema.json")).unwrap();
        schema.styles.retain(|r| r.field == field);
        assert_eq!(schema.styles.len(), 1);
        driver_case(&schema, None);
    }
    storage_errors(None);
    default_cases(&data, None);
    codec_cases(&data);
    let mut rows = std::mem::take(&mut data.styles);
    emit(&data);
    row_cases(&data);
    storage_case(&data, 0, None);
    driver_case(&data, None);
    while !rows.is_empty() {
        data.styles = rows.drain(..rows.len().min(8)).collect();
        emit(&data);
        row_cases(&data);
        storage_case(&data, 0, None);
        driver_case(&data, None);
    }
    for mode in 1..=3 {
        storage_case(&data, mode, None);
    }
    for flag in 0u8..16 {
        for (row, kind) in data.styles.iter_mut().zip([
            "line-height",
            "dimension",
            "tracks",
            "placement",
            "transitions",
            "animations",
            "f32",
            "enum:Display",
        ]) {
            row.codec = kind.into();
            row.field = "custom-xy_demo 2_test".into();
            row.rare = flag & 1 != 0;
            row.admits_auto = flag & 2 != 0;
            row.refuses_percent = flag & 4 != 0;
            row.ends = flag & 8 != 0;
        }
        emit(&data);
        row_cases(&data);
    }
    let mut invalid: Schema =
        serde_json::from_str(include_str!("../../tables/schema.json")).unwrap();
    invalid.styles.truncate(3);
    for codec in ["garbage".to_string(), "☃".repeat(200)] {
        let failure = std::process::Command::new(std::env::current_exe().unwrap())
            .arg(&codec)
            .output()
            .unwrap();
        assert_eq!(failure.status.code(), Some(86));
        invalid.styles[2].codec = codec;
        record(
            &invalid,
            std::str::from_utf8(&failure.stderr).unwrap(),
            true,
        );
    }
}
fn codec_record(op: u8, kind: u32, detail: &str, arg: &str, result: Option<&str>) {
    let mut bytes = vec![op, kind as u8];
    bytes.extend((detail.len() as u32).to_le_bytes());
    bytes.extend((arg.len() as u32).to_le_bytes());
    bytes.extend(result.map_or(u32::MAX, |s| s.len() as u32).to_le_bytes());
    bytes.extend(detail.as_bytes());
    bytes.extend(arg.as_bytes());
    bytes.extend(result.unwrap_or_default().as_bytes());
    vector("codec", &bytes);
}

fn codec_cases(schema: &Schema) {
    let codec = parse_codec("enum:Custom");
    let (kind, detail) = codec.ks_kind();
    let raw = "a_b-f";
    codec_record(1, kind, detail, raw, Some(&codec.decode_expr(raw, false)));
    let mut seen = std::collections::BTreeSet::new();
    for row in &schema.styles {
        let codec = parse_codec(&row.codec);
        let (kind, detail) = codec.ks_kind();
        let id = pascal(&row.field);
        if seen.insert(row.codec.as_str()) {
            codec_record(0, kind, detail, "", Some(&codec.rust_type()));
            codec_record(
                1,
                kind,
                detail,
                &id,
                Some(&codec.decode_expr(&id, row.admits_auto)),
            );
            codec_record(2, kind, detail, "src.v", Some(&codec.encode_stmt("src.v")));
            codec_record(
                3,
                kind,
                detail,
                "",
                Some(if codec.is_copy() { "1" } else { "0" }),
            );
        }
        codec_record(6, u32::from(row.rare), "", &row.field, Some(&at(row)));
    }
    for id in [
        "GridAutoFlow",
        "GridTemplateColumns",
        "GridTemplateRows",
        "GridColumn",
        "GridRow",
        "JustifyItems",
        "Height",
        "GridAuto",
        "",
    ] {
        for (op, seam) in [(4, GridSeam::Decode), (5, GridSeam::Dynamic)] {
            let mut text = String::new();
            let ok = emit_grid_seam(&mut text, id, seam);
            codec_record(op, 0, "", id, ok.then_some(text.as_str()));
        }
    }
}

fn row_cases(schema: &Schema) {
    let rows = ks_schema_rows(schema);
    for mode in 0u8..4 {
        let mut text = String::new();
        match mode {
            0 => emit_style_encoding(&mut text, schema),
            1 => emit_rare_copy(&mut text, schema),
            2 => emit_cold_copy(&mut text, schema),
            _ => emit_inherited_colors(&mut text, schema),
        }
        let mut bytes = vec![mode];
        bytes.extend((rows.len() as u32).to_le_bytes());
        bytes.extend((text.len() as u32).to_le_bytes());
        bytes.extend(&rows);
        bytes.extend(text.as_bytes());
        vector("rowcode", &bytes);
    }
}
fn default_case(
    mode: u8,
    codec: &Codec,
    field: &str,
    value: &serde_json::Value,
    colors: &[[String; 8]],
    failure: Option<&str>,
) {
    let generated;
    let answer = if let Some(s) = failure {
        s
    } else {
        generated = match mode {
            0 => codec.default_expr(value, field),
            1 => default_of(codec, value, field, colors),
            _ => role_default(colors, value.as_str().unwrap(), field),
        };
        &generated
    };
    let (kind, detail) = codec.ks_kind();
    let (ty, text, data) = ks_raw_default(value);
    let roles = ks_roles(colors);
    let mut bytes = vec![mode, kind as u8, ty as u8, u8::from(failure.is_some())];
    for n in [
        detail.len(),
        field.len(),
        text.len(),
        data.len(),
        roles.len(),
        answer.len(),
    ] {
        bytes.extend((n as u32).to_le_bytes());
    }
    bytes.extend(detail.as_bytes());
    bytes.extend(field.as_bytes());
    bytes.extend(text.as_bytes());
    for word in data {
        bytes.extend(word.to_le_bytes());
    }
    bytes.extend(roles);
    bytes.extend(answer.as_bytes());
    vector("defaults", &bytes);
}
fn default_cases(schema: &Schema, child: Option<usize>) {
    use serde_json::json;
    let invalid = [
        ("dimension", json!(null)),
        ("dimension", json!(true)),
        ("dimension", json!("bad")),
        ("line-height", json!(null)),
        (
            "line-height",
            json!("AA \r\u{80}\u{a0}\u{a1}\u{ae}\t\n\\\"'\u{0}\u{1b}\u{301}\u{200b}☃"),
        ),
        ("auto-i32", json!("no")),
        ("auto-color", json!("no")),
        ("f32", json!("zero")),
        ("u8", json!(256)),
        ("u8", json!(-1)),
        ("u16", json!(65536)),
        ("u32", json!(4294967296u64)),
        ("i32", json!(-2147483649i64)),
        ("i32", json!(2147483648u64)),
        ("i32", json!(0.25)),
        ("color", json!(true)),
        ("color", json!(-1)),
        ("vec2", json!(true)),
        ("vec2", json!([])),
        ("vec2", json!([1])),
        ("vec2", json!(["a", 1])),
        ("vec2", json!([0, false])),
        ("paint", json!("purple")),
        ("tracks", json!(0)),
        ("placement", json!(0)),
        ("transitions", json!(0)),
        ("animations", json!(0)),
        ("enum:Test", json!(7)),
        ("color", json!("missingRole")),
        ("current-color", json!("not-a-role")),
    ];
    let trial = |i: usize, failure: Option<&str>| {
        let (name, value) = &invalid[i];
        let mode = u8::from(i >= invalid.len() - 2);
        default_case(mode, &parse_codec(name), "err", value, &[], failure);
    };
    if let Some(i) = child {
        std::panic::set_hook(Box::new(|info| {
            if let Some(s) = info.payload().downcast_ref::<String>() {
                eprint!("{s}");
                std::process::exit(86);
            }
            if let Some(s) = info.payload().downcast_ref::<&str>() {
                eprint!("{s}");
                std::process::exit(86);
            }
        }));
        trial(i, None);
        panic!("expected refusal");
    }
    for i in 0..invalid.len() {
        let failure = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--bad-default")
            .arg(i.to_string())
            .output()
            .unwrap();
        assert_eq!(failure.status.code(), Some(86));
        trial(i, Some(std::str::from_utf8(&failure.stderr).unwrap()));
    }
    for row in &schema.styles {
        let codec = parse_codec(&row.codec);
        let colors = if matches!(codec, Codec::ColorValue | Codec::KeywordColor(_))
            && row.default.is_string()
        {
            schema.colors.as_slice()
        } else {
            &[]
        };
        default_case(1, &codec, &row.field, &row.default, colors, None);
    }
    for (name, value) in [
        ("u8", json!(255)),
        ("u16", json!(65535)),
        ("u32", json!(4294967295u64)),
        ("i32", json!(-2147483648i64)),
        ("i32", json!(2147483647)),
        ("i32", json!(-0.0)),
        ("current-color", json!(4294967295u64)),
        ("auto-color", json!("auto")),
        ("color", json!(17)),
        ("dimension", json!(-0.0)),
        ("dimension", json!(1.25)),
        ("f32", json!(1.0e-25)),
        ("vec2", json!([-0.0, 1.125, 7])),
        ("enum:Test", json!("reD-gold_foo")),
    ] {
        default_case(0, &parse_codec(name), "boundary", &value, &[], None);
    }
    for name in ["CanvasText", "symbol"] {
        default_case(
            2,
            &Codec::ColorValue,
            "color",
            &json!(name),
            &schema.colors,
            None,
        );
    }
}
fn storage_case(schema: &Schema, mode: u8, failure: Option<&str>) {
    let (input, words) = ks_pack_storage(schema);
    let colors = ks_roles(&schema.colors);
    let mut answer = String::new();
    if let Some(error) = failure {
        answer.push_str(error);
    } else {
        match mode {
            0 => emit_style_storage(&mut answer, schema),
            1 => emit_rare(&mut answer, schema),
            2 => emit_cold(&mut answer, schema),
            3 => emit_separate(&mut answer, schema),
            _ => unreachable!(),
        }
    }
    let mut bytes = vec![mode, u8::from(failure.is_some())];
    for n in [input.len(), words.len(), colors.len(), answer.len()] {
        bytes.extend((n as u32).to_le_bytes());
    }
    bytes.extend(input);
    for word in words {
        bytes.extend(word.to_le_bytes());
    }
    bytes.extend(colors);
    bytes.extend(answer.as_bytes());
    vector("storage", &bytes);
}
fn storage_errors(child: Option<usize>) {
    if child.is_some() {
        std::panic::set_hook(Box::new(|info| {
            if let Some(s) = info.payload().downcast_ref::<String>() {
                eprint!("{s}");
                std::process::exit(86);
            }
            if let Some(s) = info.payload().downcast_ref::<&str>() {
                eprint!("{s}");
                std::process::exit(86);
            }
        }));
    }
    for index in 0..9 {
        if child.is_some() && child != Some(index) {
            continue;
        }
        let mut schema: Schema =
            serde_json::from_str(include_str!("../../tables/schema.json")).unwrap();
        schema.styles.truncate(1);
        let row = &mut schema.styles[0];
        row.rare = matches!(index, 0 | 1 | 4 | 8);
        row.cold = matches!(index, 1 | 2 | 5);
        row.inherited = matches!(index, 0 | 2 | 3);
        row.separate = matches!(index, 3 | 4 | 5);
        if index == 6 {
            row.codec = "not-a-codec".to_string();
        }
        if index == 7 {
            row.default = serde_json::Value::Null;
            row.codec = "dimension".into();
        }
        if index == 8 {
            row.codec = "u8".into();
            row.default = serde_json::json!(256);
        }
        if child.is_some() {
            storage_case(&schema, 0, None);
            panic!("expected storage error");
        }
        let failure = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--bad-storage")
            .arg(index.to_string())
            .output()
            .unwrap();
        assert_eq!(failure.status.code(), Some(86));
        storage_case(
            &schema,
            0,
            Some(std::str::from_utf8(&failure.stderr).unwrap()),
        );
    }
}
fn driver_case(schema: &Schema, failure: Option<&str>) {
    let (input, words) = ks_pack_storage(schema);
    let colors = ks_roles(&schema.colors);
    let names = ks_keywords(schema);
    let answer = failure
        .map(str::to_string)
        .unwrap_or_else(|| generate(schema));
    let mut bytes = vec![u8::from(failure.is_some())];
    for n in [
        input.len(),
        words.len(),
        colors.len(),
        names.len(),
        answer.len(),
    ] {
        bytes.extend((n as u32).to_le_bytes());
    }
    bytes.extend(input);
    for word in words {
        bytes.extend(word.to_le_bytes());
    }
    bytes.extend(colors);
    bytes.extend(names);
    bytes.extend(answer.as_bytes());
    vector("driver", &bytes);
}

fn driver_errors(child: bool) {
    let mut schema: Schema =
        serde_json::from_str(include_str!("../../tables/schema.json")).unwrap();
    schema.styles.truncate(1);
    schema.styles[0].codec = "u8".to_owned();
    schema.styles[0].default = serde_json::json!(0);
    schema.styles[0].keywords = None;
    if child {
        std::panic::set_hook(Box::new(|info| {
            if let Some(s) = info.payload().downcast_ref::<String>() {
                eprint!("{s}");
                std::process::exit(86);
            }
            if let Some(s) = info.payload().downcast_ref::<&str>() {
                eprint!("{s}");
                std::process::exit(86);
            }
        }));
        driver_case(&schema, None);
        panic!("missing keyword group was accepted");
    }
    let failure = std::process::Command::new(std::env::current_exe().unwrap())
        .arg("--bad-keywords")
        .output()
        .unwrap();
    assert_eq!(failure.status.code(), Some(86));
    driver_case(&schema, Some(std::str::from_utf8(&failure.stderr).unwrap()));
    for (name, kind) in [
        ("custom-track", "tracks"),
        ("non_grid", "placement"),
        ("full_value", "u16"),
        ("test_width", "u32"),
    ] {
        schema.styles[0].field = name.to_string();
        schema.styles[0].codec = kind.to_string();
        if matches!(kind, "tracks" | "placement") {
            let original: Schema =
                serde_json::from_str(include_str!("../../tables/schema.json")).unwrap();
            schema.styles[0].default = original
                .styles
                .into_iter()
                .find(|r| r.codec == kind)
                .unwrap()
                .default;
        } else {
            schema.styles[0].default = serde_json::json!(1);
        }
        driver_case(&schema, None);
    }
}

fn raw_case(input: &[u8]) {
    let answer = raw_generate(input);
    let mut bytes = (input.len() as u32).to_le_bytes().to_vec();
    bytes.extend(
        answer
            .as_ref()
            .map_or(u32::MAX, |x| x.len() as u32)
            .to_le_bytes(),
    );
    bytes.extend(input);
    if let Some(valid) = answer {
        bytes.extend(valid);
    }
    vector("input", &bytes);
}

fn input_cases() {
    use serde_json::{json, Value};
    let blank = json!({
        "schemaVersion": 0, "nodeTypes": [], "ariaRoles": [], "props": [], "enums": {},
        "styles": [], "opcodes": [], "symbols": [], "symbolAliases": [], "symbolGlyphs": [],
        "materials": [], "buttonStyles": [], "colors": [], "textStyleBodies": [],
        "textStyles": [], "lengths": [], "lengthRamps": [], "metrics": [], "scale": [],
        "controls": [], "roles": []
    });
    let trial = |schema: &Value| raw_case(&serde_json::to_vec(schema).unwrap());
    trial(&blank);
    let basis = blank.to_string();
    for depth in [62, 63, 64, 65, 126, 127, 128, 129] {
        let nested = format!("{}0{}", "[".repeat(depth), "]".repeat(depth));
        raw_case(format!("{{\"extra\":{nested},{}", &basis[1..]).as_bytes());
    }
    let deep = format!("{}0{}", "[".repeat(65), "]".repeat(65));
    for (key, value) in [
        ("nodeTypes", r#"[{"name":"a","id":1,"extra":DEEP}]"#),
        ("opcodes", r#"[{"name":"b","id":1,"extra":DEEP}]"#),
        ("props", r#"[{"name":"a","id":1,"kind":"x","more":DEEP}]"#),
        (
            "enums",
            r#"{"z":{"values":[],"default":"","unknown":DEEP}}"#,
        ),
        (
            "styles",
            r#"[{"field":"a","bit":0,"codec":"dimension","default":"auto","extra":DEEP}]"#,
        ),
        (
            "styles",
            r#"[{"field":"a","bit":0,"codec":"f32","default":0,"hosts":[{"host":"x","fidelity":"y","why":"z","extra":DEEP}]}]"#,
        ),
        ("roles", r#"[{"unknown":DEEP}]"#),
    ] {
        let mut schema = blank.clone();
        schema[key] = serde_json::Value::String("ENTRY".into());
        let text = schema
            .to_string()
            .replace("\"ENTRY\"", &value.replace("DEEP", &deep));
        raw_case(text.as_bytes());
    }
    for bad in ["]", " ", ",]", "null]"] {
        let k = format!("{{\"extra\":{deep}{bad},{}", &basis[1..]);
        raw_case(k.as_bytes());
    }
    for depth in [60, 61, 62, 63, 64, 124, 125, 127] {
        let v = format!("{}0{}", "[".repeat(depth), "]".repeat(depth));
        let value = format!("[[{v}]]");
        raw_case(
            basis
                .replace("\"scale\":[]", &format!("\"scale\":{value}"))
                .as_bytes(),
        );
    }
    for leaf in ["1e999", "\"\\ud800\"", "true", "null"] {
        let v = format!("{}{leaf}{}", "[".repeat(66), "]".repeat(66));
        raw_case(
            basis
                .replace("\"scale\":[]", &format!("\"scale\":[[{v}]]"))
                .as_bytes(),
        );
    }
    let mut limit = blank.clone();
    limit["schemaVersion"] = json!(4294967295u32);
    trial(&limit);
    limit["styles"] = json!([{"field":"u", "bit":0, "codec":"u8", "default":1, "keywords":1}]);
    trial(&limit);
    limit["styles"][0]["keywords"] = json!("Distinct");
    limit["styles"][0]["hosts"] =
        json!([{"host":"a","on":"b","fidelity":"c","why":"d","note":true}]);
    trial(&limit);
    limit["styles"][0]["text"] = json!(3);
    trial(&limit);
    for key in blank.as_object().unwrap().keys() {
        let mut schema = blank.clone();
        schema.as_object_mut().unwrap().remove(key);
        trial(&schema);
        schema[key] = Value::Null;
        trial(&schema);
    }
    let original: Value = serde_json::from_str(include_str!("../../tables/schema.json")).unwrap();
    for key in blank.as_object().unwrap().keys() {
        if key == "schemaVersion" || key == "enums" {
            continue;
        }
        let mut schema = blank.clone();
        schema[key] = json!([original[key][0]]);
        trial(&schema);
        schema[key] = json!([false]);
        trial(&schema);
    }
    let mut schema = blank.clone();
    schema["enums"] = json!({"Example":{"values":["A","B"],"default":"B","refused":["C"]}});
    schema["props"] = json!([{"id":65535,"name":"a","kind":"str","image_hint":[["a"],"b"],"styleable":true,"measure":false}]);
    schema["roles"] = json!([{"role":"tab","memberRoles":["a"],"memberTags":[],"scope":"all","axis":"x","orientation":true,"wraps":false,"press":true,"ends":true,"tabEntry":null}]);
    schema["metrics"] = json!([["a", 0.5, -10, 5.1e-7]]);
    schema["colors"] = json!([["Foo", "a", "b", "c", "d", "e", "f", "g"]]);
    schema["styles"] = json!([
        {"bit":0,"field":"alt_width","codec":"dimension","default":-1.25,"admitsAuto":true,"inherited":true,"refusesPercent":true},
        {"bit":1,"field":"a_b","codec":"vec2","default":[2,-3.75],"rare":true,"capability":"x","hosts":[{"host":"web","on":null,"fidelity":"x","why":"z"}]},
        {"bit":2,"field":"safe_area","codec":"u8","default":4,"cold":true,"keywords":"SafeArea"},
        {"bit":3,"field":"border_color","codec":"color","default":"Foo"}
    ]);
    trial(&schema);
    for (key, value) in [
        ("bit", json!(-1)),
        ("bit", json!(4294967296u64)),
        ("bit", json!(0.0)),
        ("codec", json!(true)),
        ("field", json!(null)),
        ("ends", json!("true")),
        ("keywords", json!(0)),
        ("rare", json!(null)),
        ("hosts", json!([{}])),
        ("layout", json!(1)),
        ("capability", json!(false)),
        ("text", json!([])),
    ] {
        let mut invalid = schema.clone();
        invalid["styles"][0][key] = value;
        trial(&invalid);
    }
    for (key, row) in [
        (
            "colors",
            json!(["a", "a", "b", "c", "d", "e", "f", "g", "i"]),
        ),
        (
            "props",
            json!({"id":0,"name":"foo","kind":"text","image_hint":null}),
        ),
        ("symbolGlyphs", json!(["a", false, "c", true])),
        (
            "textStyles",
            json!(["a", "b", "c", "d", [0, 1, 65536, 3], [], [0, [], 0, null]]),
        ),
        (
            "textStyles",
            json!(["a", "b", "c", "d", [0, 1, 2, 3], [], [0, [], 0, null, 5]]),
        ),
        (
            "textStyles",
            json!(["a", "b", "c", "d", [0, 1, 2, 3], [], [0, ["x"], 0, null]]),
        ),
        ("props", json!({"id":65536,"name":"foo","kind":"text"})),
        ("nodeTypes", json!({"id":256,"name":"foo"})),
        ("metrics", json!([true])),
        ("scale", json!(false)),
        ("lengthRamps", json!(["x", ["1"]])),
        ("symbolGlyphs", json!(["a", "b", "c", 0])),
        ("colors", json!(["a", "b", "c", "d", "e", "f", "g", 0])),
        (
            "textStyles",
            json!(["a", "b", "c", "d", [0, 1, 2, 3], [], [0, [], false, null]]),
        ),
        (
            "textStyles",
            json!(["a", "b", "c", "d", [0, 1, 2], [], [0, [], 0, null]]),
        ),
    ] {
        let mut invalid = blank.clone();
        invalid[key] = json!([row]);
        trial(&invalid);
    }
    let mut invalid = schema.clone();
    invalid["roles"][0]["unexpected"] = json!(true);
    trial(&invalid);
    invalid = schema.clone();
    invalid["enums"]["Example"]["refused"] = json!([0]);
    trial(&invalid);
    let json = schema.to_string();
    for (a, b) in [
        (
            "\"field\":\"alt_width\"",
            "\"field\":\"a\",\"field\":\"alt_width\"",
        ),
        (
            "\"codec\":\"dimension\"",
            "\"codec\":\"u8\",\"codec\":\"dimension\"",
        ),
        ("\"default\":-1.25", "\"default\":0,\"default\":-1.25"),
        (
            "\"keywords\":\"SafeArea\"",
            "\"keywords\":null,\"keywords\":\"SafeArea\"",
        ),
        ("alt_width", "alt_\\u0077idth"),
        ("a_b", "\\uD83D\\uDE00_b"),
        ("a_b", "a\\q"),
        ("a_b", "\\uD800"),
        ("a_b", "\\uDC00"),
        ("a_b", "\\uD800\\u0041"),
        ("\"bit\":0", "\"bit\":1,\"bit\":0"),
        ("\"rare\":true", "\"rare\":true,\"rare\":true"),
        (
            "\"schemaVersion\":0",
            "\"schemaVersion\":1,\"schemaVersion\":0",
        ),
        ("1.25", "1e430"),
        ("1.25", "01.25"),
        ("1.25", "1."),
        ("1.25", "1e"),
    ] {
        assert!(json.contains(a));
        raw_case(json.replace(a, b).as_bytes());
    }
    for text in [
        "",
        "null",
        "{}",
        "[]",
        "{",
        "[}",
        "{\"a\":1,}",
        "{\"a\":}",
        "[]{}",
        "false",
        " {x: 1}",
    ] {
        raw_case(text.as_bytes());
    }
    raw_case(&[0xff]);
}
