// Private routines are taken verbatim from the pinned source by harvest.py.
// Exercise actual admission calls from the tests before forwarding unchanged.
use exact_js_admit::{admit_source, GrantedCapabilities, ModuleOrigin};
use exact_js_prelude::check_forbidden_globals;
use exact_js_ts_build::{AdmitCounts, BuildError, Location};
use serde::Deserialize;
use std::{collections::BTreeMap, time::Instant};

fn bundle_error(message: impl Into<String>) -> BuildError {
    BuildError::new("contract-ts-bundle", message)
}

fn map_case(bundle: &str, raw: &str, inputs: &[&str]) {
    let case = CASE.fetch_add(1, Ordering::Relaxed);
    let lines: Vec<_> = bundle.split_inclusive('\n').collect();
    let map: SourceMap = serde_json::from_str(raw).unwrap();
    let expected = decode_line_origins(raw, &lines, inputs);
    let mut rows = vec![];
    for line in &lines {
        rows.extend([line.trim().is_empty() as u32, 0, 0, 0, 0]);
    }
    let origins: Vec<_> = map
        .sources
        .iter()
        .map(|p| node_module_pkg(p).is_some() as u32)
        .collect();
    println!("fn test_map{case}()->bool:\n  facets no_gc, fuel");
    println!("  var rows:FixedArray[u32,{}]=fixed_new()", rows.len());
    println!(
        "  var origins:FixedArray[u32,{}]=fixed_new()",
        origins.len()
    );
    for (i, r) in rows.iter().enumerate() {
        if *r != 0 {
            println!("  rows[{i}]={r}");
        }
    }
    for (i, r) in origins.iter().enumerate() {
        if *r != 0 {
            println!("  origins[{i}]={r}");
        }
    }
    println!("  let ok=ts_origins(map:{},origins:origins.as_slice(),names:{},edit rows:rows.as_mut_slice())",literal(map.mappings.as_bytes()),map.names.len());
    let Ok((hints, locs)) = expected else {
        println!("  return not ok");
        return;
    };
    println!("  if not ok: return false");
    for (i, (hint, loc)) in hints.iter().zip(&locs).enumerate() {
        rows[5 * i + 1] = (*hint == ModuleOrigin::NodeModules) as u32;
        if let Some(loc) = loc {
            rows[5 * i + 2] = map
                .sources
                .iter()
                .position(|p| Some(p.as_str()) == loc.file.to_str())
                .unwrap() as u32
                + 1;
            rows[5 * i + 3] = loc.line;
            rows[5 * i + 4] = loc.col;
        }
    }
    let raw: Vec<_> = rows.iter().flat_map(|x| x.to_le_bytes()).collect();
    println!("  let expected={}", literal(&raw));
    println!("  for j in 0..<rows.len:\n    if rows[j]!=expected.read_u32_le(4*j): return false\n  return true");
}
fn admit_bundle_with_origins(
    bundle: &str,
    map: &str,
    inputs: &[&str],
    grants: GrantedCapabilities,
) -> Result<(String, bool, AdmitCounts), BuildError> {
    map_case(bundle, map, inputs);
    exact_js_ts_build::admit_bundle_with_origins(bundle, map, inputs, grants)
}
fn map_cases() {
    println!("from \"origins.lsrk\" import ts_origins, ts_decode");
    seeded_admission_bypass_is_refused();
    seeded_unmapped_code_between_dependency_lines_stays_strict();
    seeded_malformed_source_map_refuses();
    seeded_intl_witnesses_are_references();
    seeded_origin_attribution_separates_app_and_node_modules();
    seeded_authored_strings_cannot_spoof_origin_or_intl();
    seeded_w10_linear_admission_cost_law_and_excess_work_refused();
    seeded_post_tree_shake_env_branch_admitted_while_bare_process_refused();
    admission_refusal_maps_back_to_source_location_and_hints_dynamic_indexing();
    for mappings in [
        "AAAA;;AAAA;ACAA",
        "AAAA,A;AAAA;;AAAA",
        "AAAAA,CAAC;A",
        "AAAA,ACAA;;",
        "A;AAAA;;AAAA",
        "AAAA;;;",
        ";AAAA;;AAAA",
        "AAAAC",
        "AAAA,B",
        "ACAA;ADAA",
        "AAAA,",
        ";;;;;AAAA",
    ] {
        let sources = ["node_modules/pkg/f.ts", "app.ts"];
        let map =
            serde_json::json!({"version":3,"sources":sources,"names":["x"],"mappings":mappings})
                .to_string();
        map_case("code\n \n\t\nend", &map, &sources);
    }
    for (i, s) in [
        "",
        "A",
        "B",
        "C",
        "F",
        "AA",
        "AAA",
        "AAAA",
        "AAAAA",
        "AAAAAA",
        "IAAA",
        "gBAAA",
        "gggggggA",
        "//////D",
        "//////H",
        "ggggggI",
        "gggggg+",
        "AA+/////HA",
        "AAAggggggI",
        "ADAA",
        "ADAD",
        "AAAAA=",
        "aA",
        "?",
        "/",
        "Z",
        "0",
        "9",
        "+",
        "/A",
        "hB",
        "__",
        "!",
    ]
    .iter()
    .enumerate()
    {
        let mut offsets = [3i64; 5];
        let n = decode_segment(s, &mut offsets).unwrap_or(0);
        println!("fn test_segment{i}()->bool:\n  facets no_gc, fuel\n  var data:FixedArray[i64,5]=fixed_new()\n  for i in 0..<5:\n    data[i]=3");
        println!(
            "  if ts_decode(s:{},edit offsets:data.as_mut_slice())!={n}: return false",
            literal(s.as_bytes())
        );
        for (j, a) in offsets.iter().enumerate() {
            println!("  if data[{j}]!= {a}: return false");
        }
        println!("  return true");
    }
}
