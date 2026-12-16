use std::fmt::Write;
struct Req<'a> {
    entry_file: &'a str,
    expected_sources: &'a [String],
}
struct Work {
    allow_ts_extensions: bool,
}

fn main() {
    println!("from \"driver.lsrk\" import ts_harness, ts_config, ts_bind, ts_argv");
    let cases = [
        ("app.ts", vec![]),
        ("a.ts.ts", vec!["check".into()]),
        ("dir/app", vec!["a".into(), "b\\\"".into()]),
        ("\"é.ts", vec!["x\n\0".into(), "x".into(), "".into()]),
        ("", (0..12).map(|i| format!("f{i}")).collect()),
    ];
    for (i, (entry, keys)) in cases.iter().enumerate() {
        let extensions = i % 2 == 1;
        let (harness, config, first) = files(
            Req {
                entry_file: entry,
                expected_sources: keys,
            },
            Work {
                allow_ts_extensions: extensions,
            },
        );
        println!(
            "fn test_harness{i}()->bool:\n  facets no_gc, fuel\n  let entry={}",
            literal(entry.as_bytes())
        );
        println!("  var h:FixedArray[u8,{}]=fixed_new()\n  var c:FixedArray[u8,{}]=fixed_new()\n  var ends:FixedArray[u32,{}]=fixed_new()",harness.len(),config.len(),keys.len().max(1));
        let mut offset = 0;
        for (j, k) in keys.iter().enumerate() {
            offset += k.len();
            println!("  ends[{j}]={offset}");
        }
        println!("  let n=ts_harness(entry:,names:{},ends:ends.as_slice().take({}),edit dst:h.as_mut_slice())",literal(keys.concat().as_bytes()),keys.len());
        println!(
            "  if n!={} or not h.as_slice().eq_at(0,{}): return false",
            (first as u64) << 32 | harness.len() as u64,
            literal(harness.as_bytes())
        );
        println!("  if ts_config(entry:,extensions:{extensions},edit dst:c.as_mut_slice())!={}: return false",config.len());
        println!(
            "  return c.as_slice().eq_at(0,{})",
            literal(config.as_bytes())
        );
    }
    println!("fn test_arguments()->bool:\n  facets no_gc, fuel\n  var dst:FixedArray[u8,512]=fixed_new()");
    let args = commands();
    for (i, words) in args.iter().enumerate() {
        let data = words.join("\0");
        println!("  if ts_argv(kind:{},entry:b\"app.ts\",definitions:b\"--define:test\",edit dst:dst.as_mut_slice())!={}: return false",i+1,data.len());
        println!(
            "  if not dst.as_slice().eq_at(0,{}): return false",
            literal(data.as_bytes())
        );
    }
    let bundle = "var __exactApp={};";
    let result = bind(bundle);
    println!(
        "  if ts_bind(s:{},edit dst:dst.as_mut_slice())!={}: return false",
        literal(bundle.as_bytes()),
        result.len()
    );
    println!(
        "  return dst.as_slice().eq_at(0,{})",
        literal(result.as_bytes())
    );
}
