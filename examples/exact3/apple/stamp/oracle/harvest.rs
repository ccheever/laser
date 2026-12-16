use exact_apple_stamp::manifest_impact::*;
use std::hint::black_box;
use std::time::Instant;

fn lit(data: impl AsRef<[u8]>) -> String {
    let mut s = String::from("b\"");
    for &b in data.as_ref() {
        match b {
            32..=126 if b != b'"' && b != b'\\' => s.push(b as char),
            _ => s.push_str(&format!("\\x{b:02x}")),
        }
    }
    s.push('"');
    s
}

fn vector(group: &str, check: String) {
    println!("V\t{group}\t{check}");
}

fn lookup(scope: u32, key: &str) -> u32 {
    match scope {
        0 => top_level(key),
        1 => app_key(key),
        2 => host_platform(key),
        3 => host_ios_key(key),
        _ => None,
    }
    .map_or(0, |tag| tag as u32 + 1)
}

fn impacts() -> Vec<(u32, String)> {
    let mut cases = Vec::new();
    let mut seed: u32 = 42017;
    for (i, table) in [
        TOP_LEVEL_IMPACT,
        APP_KEY_IMPACT,
        HOST_PLATFORM_IMPACT,
        HOST_IOS_KEY_IMPACT,
    ]
    .iter()
    .enumerate()
    {
        let scope = u32::try_from(i).unwrap();
        for &(key, _) in *table {
            cases.push((scope, key.to_owned()));
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut changed = key.to_owned();
            changed.insert(seed as usize % (key.len() + 1), '!');
            cases.push((scope, changed));
        }
        for key in ["", "z", "é", "a", "app", "ios", "host", "urlSchemes", "\0"] {
            cases.push((scope, key.into()));
        }
    }
    // Unknown keys in seeded_unknown_manifest_key_fails_closed_at_every_scope.
    let tests = include_str!(env!("AST_CASES"));
    for (scope, key) in [
        (0, "unexpected_top_key"),
        (1, "rogue"),
        (2, "plan9"),
        (3, "rogueIosFlag"),
    ] {
        assert!(tests.contains(&format!("\"{key}\"")));
        cases.push((scope, key.into()));
    }
    cases
}

fn bench(arm: &str) {
    let cases = impacts();
    let start = Instant::now();
    let mut sum = 0u64;
    for _ in 0..2500 {
        for (scope, key) in &cases {
            let result = if arm == "rust" {
                lookup(black_box(*scope), black_box(key))
            } else {
                ast::ast_impact(black_box(*scope), black_box(key.as_bytes())).unwrap()
            };
            sum += black_box(result) as u64;
        }
    }
    println!(
        "{} {} {}",
        start.elapsed().as_nanos(),
        cases.len() * 2500,
        sum
    );
}

fn focus(name: &str) -> bool {
    // Single threaded harness. Only the negative control selects one case.
    if std::env::var_os("AST_WATCH").is_some() {
        std::env::set_var("AST_CASE", name);
    }
    std::env::var("AST_FOCUS").map_or(true, |key| key == name)
}
fn main() {
    if std::env::args().len() == 1 {
        stamp_tests::run();
        template_icons::run();
        if !focus("extra") {
            return;
        }
        extra::harvest();
        extra::defaults();
        extra::diagnostics();
        extra::clipboard_cases();
        cases::path_vectors();
        cases::directory_cases();
        audit_boundaries();
        cases::privacy_vectors();
        schema_vectors();
        impact_wire();
    }
    if let Some(arm) = std::env::args().nth(1) {
        return bench(&arm);
    }
    for (scope, table) in [
        TOP_LEVEL_IMPACT,
        APP_KEY_IMPACT,
        HOST_PLATFORM_IMPACT,
        HOST_IOS_KEY_IMPACT,
    ]
    .iter()
    .enumerate()
    {
        for (i, &(key, tag)) in table.iter().enumerate() {
            vector(
                "manifest_impact",
                format!(
                    "ast_table_matches(scope: {scope}, i: {i}, tag: {}, name: {})",
                    tag as u32 + 1,
                    lit(key)
                ),
            );
        }
        vector(
            "manifest_impact",
            format!(
                "ast_table_matches(scope: {scope}, i: {}, tag: 0, name: {})",
                table.len(),
                lit("")
            ),
        );
    }
    vector(
        "manifest_impact",
        format!(
            "ast_table_matches(scope: 4, i: 0, tag: 0, name: {})",
            lit(CORE_ADMISSION_DIGEST)
        ),
    );
    for (scope, key) in impacts() {
        vector(
            "manifest_impact",
            format!(
                "ast_impact(scope: {scope}, key: {})=={}",
                lit(&key),
                lookup(scope, &key)
            ),
        );
    }
}

mod cases;
mod extra;
#[path = "adapter/wire.rs"]
mod wire;
include!(env!("AST_FIXTURES"));

// Retain the schema inputs that affect build.rs and drop descriptive metadata.
fn schema_vectors() {
    use serde_json::Value;
    fn compact(obj: &Value, role: u32) -> Value {
        let mut out = serde_json::Map::new();
        for (k, v) in obj["properties"].as_object().unwrap() {
            let mut leaf = serde_json::json!({"x-ios-impact":v["x-ios-impact"]});
            if let Some(next) = match (role, k.as_str()) {
                (0, "app") => Some(1),
                (0, "host") => Some(2),
                (2, "ios") => Some(3),
                _ => None,
            } {
                leaf["properties"] = compact(v, next);
            }
            out.insert(k.clone(), leaf);
        }
        Value::Object(out)
    }
    let root = std::path::PathBuf::from(std::env::var_os("RUST_TREE").unwrap());
    let schema = |path: &str| {
        serde_json::from_slice::<Value>(&std::fs::read(root.join(path)).unwrap()).unwrap()
    };
    let browser = schema("tools/browser/app.schema.json");
    let app = serde_json::json!({"properties":compact(&browser,0)});
    let apple = schema("apple/app.schema.json");
    let properties = apple["properties"]
        .as_object()
        .unwrap()
        .keys()
        .map(|k| (k.clone(), serde_json::json!({})))
        .collect::<serde_json::Map<_, _>>();
    for (s, apple) in [
        (app.clone(), false),
        (serde_json::json!({"properties":properties}), true),
    ] {
        vector(
            "build",
            format!("ast_schema(s: {},apple: {apple})==0", lit(s.to_string())),
        );
    }
    for path in [
        "/properties/app/properties",
        "/properties/host/properties/ios/properties",
    ] {
        let mut missing = app.clone();
        let map = missing.pointer_mut(path).unwrap().as_object_mut().unwrap();
        map.remove(&map.keys().next().unwrap().clone());
        vector(
            "build",
            format!(
                "ast_schema(s: {},apple: false)==7",
                lit(missing.to_string())
            ),
        );
    }
}

mod indices;

fn impact_wire() {
    for index in (0..=7).chain([u32::MAX as u64, 1 << 32, u64::MAX]) {
        let answer = indices::decode::<ManifestImpact>(index);
        println!("INDEX\t{index}\t{answer:?}");
    }
    use ManifestImpact::*;
    for v in [
        StampPlist,
        StampEntitlements,
        StampPayload,
        NativeBinary,
        MetadataOnly,
        Scoped,
    ] {
        let data = serde_json::to_vec(&v).unwrap();
        vector(
            "manifest_impact",
            format!(
                "ast_impact_roundtrip(index: {}, data: {})",
                v as u32,
                lit(data)
            ),
        );
    }
    for data in [
        b"\"sc\\u006fp ed\"".as_slice(),
        br#""sc\u006fped""#,
        br#"{"scoped":null}"#,
        br#"{"scoped":null,"x":0}"#,
        br#""native-binary" 0"#,
        br#"{}"#,
        b"null",
        b"\"\xff\"",
        br#"{"scoped":1}"#,
        br#""stamp-entitlementsx""#,
        br#""scoped"x"#,
    ] {
        let answer = serde_json::from_slice::<ManifestImpact>(data);
        trace_impact(data, &answer);
        vector(
            "manifest_impact",
            format!(
                "ast_impact_decode({})=={}",
                lit(data),
                answer.map_or(0, |x| x as u32 + 1)
            ),
        );
    }
}
fn trace_impact(data: &[u8], answer: &Result<ManifestImpact, serde_json::Error>) {
    cases::trace(
        "impact",
        &format!("{data:?} {:?}", answer.as_ref().map_err(|e| e.to_string())),
    );
}

// Release Rust sums file metadata modulo 2^64. Compute the large exact
// total independently in u128 and retain its low word in the replay.
fn audit_boundaries() {
    let size = 1u64 << 50;
    for count in [16_383u32, 16_384, 16_385] {
        let total = (u128::from(count) * u128::from(size)) as u64;
        vector(
            "fs_confined",
            format!("ast_sparse_total(count: {count},size: {size})=={total}"),
        );
    }
    for second in [0u64, 1, 2] {
        let first = u64::MAX;
        let total = first.wrapping_add(second);
        vector(
            "fs_confined",
            format!("ast_pair_total(first: {first},second: {second})=={total}"),
        );
    }
    use exact_schema::PropId;
    for id in [77u16, 333] {
        let prop = exact_plan::BindingKind::Prop as u8;
        let [lo, hi] = id.to_le_bytes();
        let expected = matches!(
            PropId::from_wire(id),
            Some(
                PropId::ReorderFor
                    | PropId::ReorderGroup
                    | PropId::TransformDragFor
                    | PropId::HeightDragFor
            )
        );
        vector(
            "gesture",
            format!(
                "ast_bridge(nodes: {},events: {},bindings: {})=={expected}",
                lit([]),
                lit([]),
                lit([prop, lo, hi])
            ),
        );
    }
}
