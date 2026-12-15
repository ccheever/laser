// Link both the original library and the scratch adapter against the same
// dependency graph. Compare individual results, including public diagnostics.
use adapted::manifest_impact as actual;
use exact_apple_stamp as rust;
use rust::manifest_impact as impact;
use serde_json::json;
use std::collections::BTreeMap;
const SEED: u64 = 0xbef0_125a_14ef_3ed1;

fn main() {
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
                ends.push(j as u32);
            }
        }
        ends.push(raw_names.len() as u32);
        let mut expected: Vec<_> = (0..ends.len() as u32 - 1).collect();
        expected.sort_by_key(|j| {
            &raw_names[ends[*j as usize] as usize..ends[*j as usize + 1] as usize]
        });
        let mut ids = vec![0; expected.len()];
        assert!(ast::ast_sort(&raw_names, &ends, &mut ids, &mut vec![0; expected.len()]).unwrap());
        compare!("sort", (&raw_names, &ends), expected, ids);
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
        json!({"seed":format!("{SEED:#x}"),"comparisons":counts})
    );
}
