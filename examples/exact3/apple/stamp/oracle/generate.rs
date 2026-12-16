// Link both the original library and the scratch adapter against the same
// dependency graph. Compare individual results, including public diagnostics.
extern crate ast;
mod indices;
#[allow(dead_code)]
#[path = "adapter/wire.rs"]
mod wire;
use adapted::manifest_impact as actual;
use exact_apple_stamp as rust;
use rust::manifest_impact as impact;
use serde_json::json;
use std::collections::BTreeMap;
const SEED: u64 = 0xbef0_125a_14ef_3ed1;

include!(env!("AST_READERS"));
include!("build_errors.rs");
include!("audit.rs");
fn main() {
    sparse::check();
    for n in [128usize, 256, (1 << 31) - 1, 1 << 31, u32::MAX as usize - 1] {
        assert_eq!(wire::next_capacity(n), (2 * n).min(u32::MAX as usize));
    }
    let panics = build_errors();
    let host = rust::host_manifest::HostPackManifest::default_for(rust::SdkTarget::Device);
    let other = adapted::host_manifest::HostPackManifest::default_for(adapted::SdkTarget::Device);
    let mut tape1 = vec![0; 2048];
    let mut tape2 = vec![0; 2048];
    let mut key_buf = vec![0; 2048];
    let mut token_buf = vec![0; 2048];
    let mut generated = vec![0; 2048];

    let copy_plan=contract::compile("component App:\n  action copy:\n    copyText(\"Diary\")\n  view:\n    button \"Copy\" press=copy\n").unwrap();
    let deep = depth_cases(&copy_plan, &host.hosts[0], &other.hosts[0]);
    let privacy = privacy_cases();
    let mut scratch = vec![0; 512];
    let mut seed = SEED;
    let temp = tempfile::tempdir().unwrap();
    let mut counts = BTreeMap::new();
    let mut debug = [0; 20];
    for c in (0..=0x10ffff).filter_map(char::from_u32) {
        let s = c.to_string();
        let n = ast::ast_refusal(0, s.as_bytes(), &[], &mut debug).unwrap();
        assert_eq!(
            &debug[..n as usize],
            format!("{s:?}").as_bytes(),
            "U+{:04x}",
            c as u32
        );
        *counts.entry("debug").or_insert(0usize) += 1;
    }
    let mut m = contract::Manifest::default();
    let plan = contract::compile_at_tier(
        "component Sample:\n  view:\n    text \"sample\"\n",
        contract::ComponentTier::Frames,
    )
    .unwrap();
    let mut old = rust::host_manifest::PlanFormatContract::current();
    let mut new = adapted::host_manifest::PlanFormatContract::current();
    let n = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut data = String::new();
    let mut rows = [0; 512];
    let mut cmd = [0; 512];
    let mut tape = [0; 512];
    let mut out = [0; 2048];
    let names = [
        "stamp-plist",
        "stamp-entitlements",
        "stamp-payload",
        "native-binary",
        "metadata-only",
        "scoped",
    ];
    let tags = [
        ".",
        "..",
        "/",
        "//",
        "./",
        "\\",
        "a",
        "-",
        "💎",
        "β",
        "app",
        "ios",
        "web",
        "device",
        "iphoneOS",
        "sim",
        "iphonesimulator",
        "Simulator",
        "neutral",
        "material",
        "terminal",
        "mac",
        "0",
        "123",
        "1.2.3",
        "007",
        "+1",
        "4294967296",
        "x.png",
        "&",
        "<>'\"",
        "\u{0}",
        "\n",
        "\r\n",
        "\u{7f}",
        "\u{1}",
        "\u{300}",
        "ios/",
        "$schema",
        "www",
        "android",
        "buildNumber",
        "name",
        "appClip",
        "alternativeNames",
        "minimumOS",
    ];
    for i in 0..n {
        let mut rand = |max: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as usize % max
        };
        data.clear();
        let r = rand(65536);
        match i % 16 {
            0 => data.push_str(tags[rand(tags.len())]),
            1 => data.push_str(&format!("{}.{r}.{}", rand(1024), rand(9999))),
            2 => data.push_str(&format!("dev.{r}.{}", tags[rand(tags.len())])),
            3 => data.push_str(&format!(
                "{}//./{r}/{}",
                tags[rand(tags.len())],
                tags[rand(tags.len())]
            )),
            4 => data.push_str(&format!(
                "{}{}",
                char::from_u32((i % 256) as u32).unwrap(),
                r
            )),
            5 if i % 256 == 5 => {
                data.push_str(&"0".repeat([0, 1, 31, 32, 33, 255, 256, 4096][rand(8)]))
            }
            _ => {
                for _ in 0..rand(10) {
                    data.push_str(tags[rand(tags.len())])
                }
            }
        }
        let s = data.as_str();
        macro_rules! compare {
            ($key:literal,$input:expr,$a:expr,$b:expr) => {{
                assert_eq!($a, $b, "{} seed={SEED:#x} i={i} input={:?}", $key, $input);
                *counts.entry($key).or_insert(0usize) += 1;
            }};
        }
        macro_rules! pair {
            ($key:literal,$module:ident,$name:ident,$($arg:expr),+)=>{{
                compare!($key,($($arg,)+),rust::$module::$name($($arg),+).map_err(|e|e.to_string()),adapted::$module::$name($($arg),+).map_err(|e|e.to_string()))
            }}
        }
        compare!(
            "sdk",
            s,
            rust::SdkTarget::parse(s)
                .map(|x| x as u32)
                .map_err(|e| e.to_string()),
            adapted::SdkTarget::parse(s)
                .map(|x| x as u32)
                .map_err(|e| e.to_string())
        );
        pair!("style", host_manifest, parse_style_column, s);
        pair!("clean", fs_confined, clean_relative, s);
        use std::os::unix::ffi::OsStrExt;
        let mut rel = s.as_bytes().to_vec();
        if i % 3 == 0 {
            rel.push((i / 3) as u8);
        }
        let relative = std::path::Path::new(std::ffi::OsStr::from_bytes(&rel));
        pair!("prefix", fs_confined, join_confined, temp.path(), relative);
        let mut raw_names = vec![0u8; rand(48)];
        for byte in &mut raw_names {
            *byte = rand(256) as u8;
        }
        let mut ends = vec![0u32];
        for j in 0..raw_names.len() {
            if rand(4) == 0 {
                ends.push(u32::try_from(j).unwrap());
            }
        }
        ends.push(u32::try_from(raw_names.len()).unwrap());
        let mut expected: Vec<_> = (0..u32::try_from(ends.len()).unwrap() - 1).collect();
        expected.sort_by_key(|j| {
            &raw_names[ends[*j as usize] as usize..ends[*j as usize + 1] as usize]
        });
        let mut ids = vec![0; expected.len()];
        assert!(ast::ast_sort(&raw_names, &ends, &mut ids, &mut vec![0; expected.len()]).unwrap());
        compare!("sort", (&raw_names, &ends), expected, ids);
        ids.fill(u32::MAX);
        assert!(
            ast::ast_sort_paths(&raw_names, &ends, &mut ids, &mut vec![0; expected.len()]).unwrap()
        );
        compare!("sort_paths", (&raw_names, &ends), expected, ids);
        let sizes = [u64::MAX - (r as u64), (i % 65536) as u64, (i % 3) as u64];
        compare!(
            "sizes",
            sizes,
            sizes.iter().copied().sum::<u64>(),
            ast::ast_sizes(&sizes).unwrap()
        );
        use exact_schema::PropId;
        let id = (i / 4) as u16;
        let prop = exact_plan::BindingKind::Prop as u8;
        let kind = prop ^ (i & 1) as u8;
        let [lo, hi] = id.to_le_bytes();
        let binding_rows = [prop ^ 1, 77, 0, kind, lo, hi];
        let bindings = &binding_rows[if i & 2 == 0 { 3 } else { 0 }..];
        let need = kind == prop
            && matches!(
                PropId::from_wire(id),
                Some(
                    PropId::ReorderFor
                        | PropId::ReorderGroup
                        | PropId::TransformDragFor
                        | PropId::HeightDragFor
                )
            );
        compare!(
            "bridge",
            bindings,
            need,
            ast::ast_bridge(&[], &[], bindings).unwrap()
        );
        pair!("id", plist, validate_bundle_id, s);
        pair!("version", plist, validate_apple_version, "Version", s);
        compare!(
            "stem",
            s,
            rust::plist::sanitize_bundle_stem(s),
            adapted::plist::sanitize_bundle_stem(s)
        );
        compare!(
            "xml",
            s,
            rust::plist::xml_escape(s),
            adapted::plist::xml_escape(s)
        );
        macro_rules! lookup {
            ($op:ident,$name:literal) => {
                compare!(
                    $name,
                    s,
                    impact::$op(s).map(|x| x as u32),
                    actual::$op(s).map(|x| x as u32)
                )
            };
        }
        lookup!(top_level, "top_level");
        lookup!(app_key, "app_key");
        lookup!(host_platform, "host_platform");
        lookup!(host_ios_key, "host_ios_key");
        let f = tags[rand(tags.len())];
        let floor = (i % 9 != 0).then_some(f);
        m.json = match i % 13 {
            0 => json!({}),
            1 => json!({"host":{"ios":{"minimumOS":false}}}),
            _ => json!({"host":{"ios":{"minimumOS":s}}}),
        };
        compare!(
            "minimum",
            (s, floor),
            rust::plist::minimum_os(&m, floor).map_err(|e| e.to_string()),
            adapted::plist::minimum_os(&m, floor).map_err(|e| e.to_string())
        );
        let bits = (r as u128) << 111 | (rand(usize::MAX) as u128);
        let mask = match i % 6 {
            0 => format!("{bits:x}"),
            1 => format!("+{bits:032X}"),
            2 => format!("1{bits:032x}"),
            3 => format!("000000000{bits:032x}"),
            _ => s.into(),
        };
        old.admitted_tables_mask.clone_from(&mask);
        new.admitted_tables_mask.clone_from(&mask);
        compare!(
            "admit",
            &mask,
            old.admits_plan(&plan).map_err(|e| e.to_string()),
            new.admits_plan(&plan).map_err(|e| e.to_string())
        );
        let key = names[rand(names.len())];
        let escaped = key.replace('a', "\\u0061").replace('s', "\\u0073");
        let mut bytes = match i % 10 {
            0 => format!("\"{key}\""),
            1 => format!("  {{\n \"{escaped}\" :null}}\r"),
            2 => format!("\"{escaped}\""),
            3 => format!("{{\"{key}\":[],\"more\":null}}"),
            4 => format!("{{\"{escaped}\":{}}}", json!(s)),
            5 => format!("{}{}{}", "[".repeat(r % 137), json!(s), "]".repeat(r % 137)),
            6 => json!(s).to_string(),
            7 => format!("\"{key}"),
            _ => format!("\"{key}\""),
        }
        .into_bytes();
        if i % 10 >= 8 {
            let at = rand(bytes.len() + 1);
            bytes.insert(at, (i / 10) as u8);
        }
        let index = match i % 16 {
            0..=7 => (i % 16) as u64,
            8 => u32::MAX as u64,
            9 => 1 << 32,
            10 => u64::MAX,
            _ => (i as u64).wrapping_mul(SEED),
        };
        compare!(
            "impact_index",
            index,
            format!("{:?}", indices::decode::<impact::ManifestImpact>(index)),
            format!("{:?}", indices::decode::<actual::ManifestImpact>(index))
        );
        let a = serde_json::from_slice::<impact::ManifestImpact>(&bytes);
        let b = serde_json::from_slice::<actual::ManifestImpact>(&bytes);
        compare!(
            "impact_json",
            &bytes,
            a.as_ref().map_or(0, |x| *x as u32 + 1),
            ast::ast_impact_decode(&bytes).unwrap()
        );
        compare!(
            "impact_serde",
            &bytes,
            a.map(|x| serde_json::to_vec(&x).unwrap())
                .map_err(|e| e.to_string()),
            b.map(|x| serde_json::to_vec(&x).unwrap())
                .map_err(|e| e.to_string())
        );
        compare!(
            "sha256",
            &bytes,
            rust::host_manifest::sha256_hex(&bytes),
            adapted::host_manifest::sha256_hex(&bytes)
        );
        let category = if i % 4 == 0 {
            [
                "photo",
                "fitness",
                "health",
                "social",
                "games",
                "productivity",
                "word-games",
                "dice-games",
                "weather",
                "video",
                "medical",
                "puzzle-games",
            ][(i / 4) % 12]
        } else {
            s
        };
        let mut output = [0; 64];
        let length = ast::ast_category(category.as_bytes(), &mut output).unwrap() as usize;
        compare!(
            "category",
            category,
            original::category(category),
            (length != 0).then(|| String::from_utf8(output[..length].to_vec()).unwrap())
        );
        let mut schema=format!(r#"{{"properties":{{"host":{{"x-ios-impact":"scoped","properties":{{"ios":{{"x-ios-impact":"scoped","properties":{{}}}}}}}},"app":{{"x-ios-impact":"scoped","properties":{{"x":{{}},"x":{{"x-ios-impact":"{key}"}}}}}},"k{r}":{{"x-ios-impact":"{escaped}"}}}}}}"#).into_bytes();
        let mut apple = if i % 7 == 0 {
            br#"{"properties":{"missing":null}}"#.to_vec()
        } else {
            br#"{"properties":{"app":{"more":1}}}"#.to_vec()
        };
        match i % 11 {
            0 => schema.insert(rand(schema.len()), (i / 11) as u8),
            1 => schema = br#"{"properties":{"a":{}}}"#.to_vec(),
            2 => schema = br#"{"properties":{"a":{"x-ios-impact":"bad"}}}"#.to_vec(),
            3 => apple = bytes.clone(),
            4 => schema = bytes.clone(),
            5 => apple = format!("{{\"properties\":{{\"k{r}\":null}}}}").into_bytes(),
            _ => (),
        }
        let cap = schema.len().max(apple.len());
        if cap > key_buf.len() {
            key_buf.resize(cap, 0);
            token_buf.resize(cap, 0);
            tape1.resize(cap, 0);
            tape2.resize(cap, 0);
        }
        let length = ast::ast_generate(
            &schema,
            &apple,
            &bytes,
            &mut tape1,
            &mut tape2,
            &mut key_buf,
            &mut token_buf,
            &mut generated,
        )
        .unwrap();
        let got = if length < 0 {
            Err(length)
        } else {
            Ok(generated[..length as usize].to_vec())
        };
        compare!(
            "generate",
            (&schema, &apple, &bytes),
            original::app_source(&schema, &apple, &bytes),
            got
        );
        let mut input = contract::Manifest::default();
        let name = [
            "link",
            "modules",
            "typescript",
            "env",
            "widgets",
            "worlds",
            "live_activities",
            "shortcuts",
            "file_handlers",
            "data",
            "protocol_handlers",
            "launch",
            "link",
            "link",
            "link",
            "rust",
        ][rand(16)];
        let val = match rand(10) {
            0 => json!(null),
            1 => json!([]),
            2 => json!({}),
            3 => json!({"store":{"ios":"[]"}}),
            4 => json!(["a", ["sqlite"], "b"]),
            5 => json!([s, "sqlite"]),
            6 => json!([["sqlite"],{"a":s}]),
            7 => json!(false),
            8 => json!(s),
            _ => json!(["sqlitex", r]),
        };
        input.json = match i % 6 {
            0 => json!({"deploy":{"store":{"ios":s}}}),
            1 => json!({"app":{(s):val}}),
            2 => {
                json!({"host":{"ios":{(["webBrowser","entitlements","infoPlist","backgroundModes","appClip",s][rand(6)]):val}}})
            }
            _ => json!({(name):val}),
        };
        compare!(
            "manifest_reason",
            &input.json,
            original::reasons(&input, &host.hosts[0]),
            current::reasons(&input, &other.hosts[0])
        );
        let grant = match i % 6 {
            0 => json!({"grants":[s,"clipboard.write"]}),
            1 => json!({"grants":[[s,"clipboard.write"]]}),
            2 => json!({"grants":[{"grants":["clipboard.write"]},s]}),
            3 => json!({"grants":s}),
            4 => json!({"not_grants":["clipboard.write"]}),
            _ => json!({"grants":[null,false,s]}),
        };
        compare!(
            "clipboard",
            &grant,
            rust::clipboard_writer(&copy_plan, &grant),
            adapted::clipboard_writer(&copy_plan, &grant)
        );
        use exact_module_schema::closure::{check_ota_containment, ArtifactKind, SurfaceEntry};
        let mut base = rust::host_manifest::empty_surface_set("id");
        let mut candidate = base.clone();
        let mut entry = SurfaceEntry {
            package_id: s.to_owned(),
            provider: "ios".into(),
            slice: "default".into(),
            symbol_kind: "view".into(),
            view_commands: vec![],
            symbol_name: r.to_string(),
            target_schema_digest: key.to_owned(),
        };
        candidate.entries.insert(entry.clone());
        match i % 6 {
            0 => base.artifact_kind = ArtifactKind::Extension,
            1 => entry.view_commands.push(s.to_owned()),
            2 => entry.target_schema_digest.clear(),
            3 => entry.symbol_kind = "operation".into(),
            4 => entry.symbol_name.push('a'),
            _ => (),
        }
        base.entries.insert(entry);
        let data = wire::surface_rows(&base, &candidate);
        let mut want = Vec::<u8>::new();
        if let Err(violations) = check_ota_containment(&[base], &[candidate]) {
            for v in violations {
                for field in [
                    (v.artifact_kind as u32).to_string(),
                    v.artifact_id,
                    v.reason,
                    v.fix,
                ] {
                    want.extend(format!("{:08x}", field.len()).as_bytes());
                    want.extend(field.as_bytes());
                }
            }
        }
        let mut result = ast::ast_containment(&data, &mut scratch).unwrap();
        while result == -1 {
            scratch.resize(scratch.len() * 2, 0);
            result = ast::ast_containment(&data, &mut scratch).unwrap();
        }
        let got = if result == 0 {
            &[][..]
        } else {
            &scratch[..usize::try_from(-3 - result).unwrap()]
        };
        compare!("containment", (&data, result), want.as_slice(), got);
        use exact_plan::builder::{Face, PlanBuilder};
        let mut builder = PlanBuilder::new(0, 0);
        let family = builder.font_family(
            if i % 3 == 0 { s } else { "family" },
            &[Face {
                source: &format!("fonts/{r}.ttf"),
                weight: [400, 600],
                stretch: [1000, 1000],
                italic: i % 2 == 0,
            }],
        );
        if i % 4 == 0 {
            for _ in 0..9 {
                builder.font_stack(&[(exact_plan::StackMemberKind::Family, Some(family))]);
            }
        }
        let font_plan = builder
            .finish()
            .unwrap_or_else(|e| panic!("i={i} family={s:?} {e:?}"));
        compare!(
            "stacks",
            s,
            rust::plist::serialize_custom_font_stacks(&font_plan),
            adapted::plist::serialize_custom_font_stacks(&font_plan)
        );
        let path = match i % 7 {
            0 => s.to_string(),
            1 => format!("M0 0h{r}v3Z"),
            2 => format!("M1,2 C3 4 5 6 8 {r}Z"),
            3 => format!("M{r} -1.25\nL3e1 4"),
            4 => format!("M0 0 A1 3 0 0 1 {r} 7"),
            5 => format!("M{r} 0h1Z M1 1h2Z"),
            _ => format!("M1 {r}{s}"),
        };
        let bounds = if i % 11 == 0 { s } else { "0 0 10 10" };
        let even = i % 2 == 0;
        let want = exact_vector::lower::template(bounds, &path, even)
            .and_then(|x| exact_vector::record::try_encode(&x))
            .map_err(|e| e.to_string());
        let code = ast::ast_shape(
            bounds.as_bytes(),
            path.as_bytes(),
            even,
            &mut rows,
            &mut cmd,
            &mut tape,
            &mut out,
        )
        .unwrap();
        let got = if code as u32 == 0 {
            Ok(out[..(code >> 32) as usize].to_vec())
        } else {
            let n = ast::ast_shape_error(code, &mut out).unwrap();
            Err(String::from_utf8(out[..n as usize].to_vec()).unwrap())
        };
        compare!("shape", (bounds, &path, even), want, got);
    }
    println!(
        "{}",
        json!({"sparse_files":[16383,16384,16385],"seed":format!("{SEED:#x}"),"comparisons":counts,"build_panics":panics,"depth_cases":deep,"privacy":privacy})
    );
}
