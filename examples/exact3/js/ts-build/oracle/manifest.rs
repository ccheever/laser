use exact_js_ts_build::{BuildError, BundleManifest, ModuleRecord, ToolDigest, ToolDigests};
use std::collections::BTreeSet;
struct Req<'a> {
    expected_sources: &'a [String],
}
struct Out<'a> {
    exports: &'a [String],
}
fn emit(name: &str, len: usize, v: &Columns) {
    println!("fn test_{name}()->bool:\n  facets no_gc, fuel\n  var dst:FixedArray[u8,{}]=fixed_new()\n  let text={}",len.max(1),literal(&v.text));
    println!("  var cuts:FixedArray[u32,{}]=fixed_new()", v.cuts.len());
    for (i, n) in v.cuts.iter().enumerate() {
        println!("  cuts[{i}]={n}");
    }
}
fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|s| s.to_string()).collect()
}
fn main() {
    println!("from \"driver.lsrk\" import ts_manifest, ts_exports");
    for i in 0..8 {
        let checker = i & 1 != 0;
        let intl = i & 2 != 0;
        let ranged = i & 4 != 0;
        let m = BundleManifest {
            format_version: 1,
            ecmascript_edition: "es2020".into(),
            exports: if ranged {
                strings(&["A", "café", "a\n\""])
            } else {
                vec![]
            },
            export_range: ranged.then_some(0..199),
            modules: if intl {
                vec![
                    ModuleRecord {
                        path: "app.ts".into(),
                        origin: "app".into(),
                        bytes_in_output: 0,
                    },
                    ModuleRecord {
                        path: "node_modules/pkg/\0".into(),
                        origin: "node_modules/pkg".into(),
                        bytes_in_output: u64::MAX,
                    },
                ]
            } else {
                vec![]
            },
            uses_intl: intl,
            defined_env: if i == 0 {
                vec![]
            } else {
                strings(&["NODE_ENV", "KEY"])
            },
            bundle_sha256: "c".repeat(64),
            tools: ToolDigests {
                bundler: ToolDigest {
                    name: "esbuild".into(),
                    version: "0.28.2".into(),
                    sha256: "a".repeat(64),
                },
                checker: checker.then(|| ToolDigest {
                    name: "tsc".into(),
                    version: "7.0.2".into(),
                    sha256: "b".repeat(64),
                }),
            },
        };
        let json = format!("{}\n", serde_json::to_string_pretty(&m).unwrap());
        let v = Columns::pack(&m);
        emit(&format!("manifest{i}"), json.len(), &v);
        println!("  var sizes:FixedArray[u64,2]=fixed_new()\n  sizes[1]=0xffffffffffffffff");
        let args=format!("text:,cuts:cuts.as_slice(),sizes:sizes.as_slice().take({}),exports:{},ranged:{ranged},start:0,end:199,intl:{intl},checker:{checker}",v.sizes.len(),m.exports.len());
        println!(
            "  if ts_manifest({args},edit dst:dst.as_mut_slice().take_mut({}))!= -1: return false",
            json.len() - 1
        );
        println!(
            "  if ts_manifest({args},edit dst:dst.as_mut_slice())!={}: return false",
            json.len()
        );
        println!(
            "  return dst.as_slice().eq_at(0,{})",
            literal(json.as_bytes())
        );
    }
    let cases: &[(&[&str], &[&str], bool)] = &[
        (&[], &[], false),
        (&["a", "a"], &["a"], false),
        (&["b", "a", "é", "b"], &["c", "d"], false),
        (&["x"], &["x", "foo", "bar", "foo"], false),
        (&["a", "a"], &["__exactLocalPump", "a"], true),
        (&[], &[], true),
        (&["", "x"], &["x"], false),
        (&["z", "b", "c"], &["z", "a", "b", "a"], false),
    ];
    for (i, (a, b, local)) in cases.iter().copied().enumerate() {
        let a = strings(a);
        let b = strings(b);
        let v = Columns::names(&a, &b, local);
        let result = difference(
            Req {
                expected_sources: &a,
            },
            Out { exports: &b },
            local,
        );
        let message = result.err().map_or(String::new(), |e| e.message);
        emit(&format!("export_set{i}"), message.len(), &v);
        println!("  var order:FixedArray[u32,{}]=fixed_new()", v.cuts.len());
        let args = format!(
            "text:,cuts:cuts.as_slice(),split:{},edit order:order.as_mut_slice()",
            a.len() + usize::from(local)
        );
        if !message.is_empty() {
            println!("  if ts_exports({args},edit dst:dst.as_mut_slice().take_mut({}))!= -1: return false",message.len()-1);
        }
        println!(
            "  if ts_exports({args},edit dst:dst.as_mut_slice())!={}: return false",
            message.len()
        );
        println!(
            "  return dst.as_slice().eq_at(0,{})",
            literal(message.as_bytes())
        );
    }
}
