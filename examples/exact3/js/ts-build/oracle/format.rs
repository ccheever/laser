fn formatting() {
    println!("from \"policy.lsrk\" import ts_site, ts_export, ts_intl_ref, ts_probe, ts_permit, ts_range");
    println!("from \"cli.lsrk\" import ts_invalid_input, ts_error");
    for (i, row) in [
        "",
        "app.ts(1,2): error TS123",
        "a(0,0): error TS",
        "a(+42,09): error TS99",
        "π(f).ts(42,1): error TSxx): error TS",
        "file(4294967295,4294967295): error TS1",
        "foo(4294967296,1): error TS1",
        "a(-1,1): error TS",
        "f(1,+): error TS",
        "a(1,,2): error TS",
        "a): error TS",
        "a(1,2) error TS",
        "a(1,2): error ts",
        "f(1,2): error TS\n",
    ]
    .iter()
    .enumerate()
    {
        println!("fn test_site{i}()->bool:\n  facets no_gc, fuel\n  var pos:FixedArray[u32,3]=fixed_new()\n  let n=ts_site(s:{},edit position:pos.as_mut_slice())",literal(row.as_bytes()));
        if let Some((f, l, c, m)) = site(row) {
            println!(
                "  return n=={} and pos[0]=={} and pos[1]=={l} and pos[2]=={c}",
                row.len() - m.len(),
                f.len()
            );
        } else {
            println!("  return n==0");
        }
    }
    for (i, s) in [
        "export {\n  scale as zeta,\n  café as alpha\n};",
        " \u{2000} ",
        "\nexport { \r\n f, x as a\u{a0}, y\t}; \n",
        "",
        "export { f };",
    ]
    .iter()
    .enumerate()
    {
        let out = collapse(s);
        println!("fn test_export{i}()->bool:\n  facets no_gc, fuel\n  var dst:FixedArray[u8,{}]=fixed_new()",out.len().max(1));
        println!(
            "  if ts_export(s:{},edit dst:dst.as_mut_slice())!={}: return false",
            literal(s.as_bytes()),
            out.len()
        );
        println!(
            "  return dst.as_slice().eq_at(0,{})",
            literal(out.as_bytes())
        );
    }
    for (i, (src, prop, reference, global)) in [
        (
            "globalThis.Intl.DateTimeFormat().format(1)",
            "Intl",
            false,
            true,
        ),
        ("const obj = {}; obj.Intl;", "Intl", false, false),
        ("Intl", "Intl", true, false),
        ("formatToParts", "formatToParts", true, false),
        ("a.formatToParts()", "formatToParts", false, false),
        ("globalThis['other']", "other", false, true),
    ]
    .iter()
    .enumerate()
    {
        println!("fn test_intl_ref{i}()->bool:\n  return ts_intl_ref(name:{},reference:{reference},global:{global})=={}",literal(prop.as_bytes()),detect_uses_intl(src));
    }
    let dir = std::env::current_dir().unwrap().join("input-probe");
    std::fs::create_dir_all(dir.join("bin")).unwrap();
    // resolve_in only tests is_file. No process is requested on these invalid names.
    for file in ["bin/esbuild", "bin/tsc"] {
        std::fs::write(dir.join(file), []).unwrap();
    }
    let tools = exact_js_ts_build::Tools::resolve_in(&dir).unwrap();
    for (i, key) in [
        "",
        "a.js",
        "../a.ts",
        "/foo.ts",
        "app.contract.d.ts",
        "__exact_check.ts",
        "./app.ts",
        "é.txt",
    ]
    .iter()
    .enumerate()
    {
        let modules = std::collections::BTreeMap::from([(key.to_string(), Vec::new())]);
        let e = exact_js_ts_build::check_collected(&tools, &modules, "", &[]).unwrap_err();
        assert_eq!(e.code(), "contract-ts-input");
        println!("fn test_invalid_input{i}()->bool:\n  facets no_gc, fuel\n  var dst:FixedArray[u8,{}]=fixed_new()",e.message.len());
        println!(
            "  if ts_invalid_input(name:{},edit dst:dst.as_mut_slice())!={}: return false",
            literal(key.as_bytes()),
            e.message.len()
        );
        println!(
            "  return dst.as_slice().eq_at(0,{})",
            literal(e.message.as_bytes())
        );
    }
    for (i, (code, path, map)) in [
        ("process.env.SECRET", "app.ts", "AAAA"),
        ("window", "app.ts", "A"),
        (
            "export function pick(k) {\n  return map[k];\n}\n",
            "app.ts",
            "AAAA;AAIA",
        ),
        ("window", "node_modules/a/x.js", "AAIA"),
    ]
    .iter()
    .enumerate()
    {
        let m =
            serde_json::json!({"version":3,"sources":[path],"names":[],"mappings":map}).to_string();
        let e = exact_js_ts_build::admit_bundle_with_origins(code, &m, &[path], Default::default())
            .unwrap_err();
        let sym = e.message.split(char::from(96)).nth(1).unwrap();
        let reason = e
            .message
            .split_once(": ")
            .unwrap()
            .1
            .split("; use ")
            .next()
            .unwrap();
        let location = e.location.as_ref();
        let line = location.map_or(0, |x| x.line);
        let col = location.map_or(0, |x| x.col);
        let dep = path.starts_with("node_modules/");
        println!("fn test_admission_error{i}()->bool:\n  facets no_gc, fuel\n  var dst:FixedArray[u8,{}]=fixed_new()",e.message.len());
        println!("  if ts_error(prelude:false,dep:{dep},symbol:{},reason:{},bundle:{},located:{},file:{},line:{line},col:{col},edit dst:dst.as_mut_slice())!={}: return false",literal(sym.as_bytes()),literal(reason.as_bytes()),if i==2 {2}else{1},location.is_some(),literal(path.as_bytes()),e.message.len());
        println!(
            "  return dst.as_slice().eq_at(0,{})",
            literal(e.message.as_bytes())
        );
    }
}
fn main() {
    formatting()
}
