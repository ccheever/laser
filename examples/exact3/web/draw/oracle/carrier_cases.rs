pub fn vectors() {
    use crate::{hex, wire};
    let app = Path::new(env!("TMPDIR")).join("paint");
    std::fs::create_dir_all(&app).unwrap();
    let app = app.canonicalize().unwrap();
    let entry = app.join("app.contract");
    let (_, sig, id) = crate::drawing_layout::number();
    let rect = r#"(func (export "draw_run") (param i32 i32 i32) (result i32) i32.const 0)"#;
    let mut manifest = serde_json::json!({});
    for (name, draw) in [("paint", rect), ("z", crate::PIXELS)] {
        let file = format!("{name}.wasm");
        let bytes = crate::module_cases::build(&sig, id, 1, 256, draw, "");
        std::fs::write(app.join(&file), bytes).unwrap();
        manifest[name] = serde_json::json!({"wasm":file,"memory_pages":1});
    }
    for (names,source) in [
        (vec!["paint"],include_str!(concat!(env!("RUST_TREE"),"/web/tests/commit-windows/drawing/app.contract"))),
        (vec!["z"],"component App:\n  view:\n    canvas surface=z(1)\n"),
        (vec!["z","paint"],"component App:\n  view:\n    column:\n      canvas surface=z(1)\n      canvas surface=paint(2)\n"),
    ] {
        std::fs::write(&entry,source).unwrap();
        let (plan,map)=contract::compile_path_mapped_with_omissions(&entry,false).unwrap();
        for t in [Transport::Worker,Transport::PageTrial]{
            let mut assets=BTreeMap::new();
            let drawings=Drawings::read(Some(&manifest),&plan,&map,&app,&mut BTreeMap::new(),&mut assets,t,&mut |path|path.canonicalize()).unwrap();
            let mut input=vec![];
            let mut answer=vec![];
            let mut table=vec![];
            let mut files=vec![];
            for name in &names {
                let drawer=&drawings.by_name[*name];
                wire::bytes(&mut input,name.as_bytes());
                wire::bytes(&mut input,&[0]);
                let key=format!("{}{}.wasm",&drawings.carrier[1..],drawer.index);
                wire::bytes(&mut input,&assets[&key]);
                input.push(drawer.pixels as u8);
            }
            for (name,d) in &drawings.by_name {
                wire::bytes(&mut table,name.as_bytes());
                let key=format!("{}{}.wasm",&drawings.carrier[1..],d.index);
                wire::bytes(&mut files,key.as_bytes());
                wire::bytes(&mut files,&assets[&key]);
            }
            wire::bytes(&mut answer,drawings.carrier.as_bytes());
            wire::bytes(&mut answer,&table);
            answer.extend(files);
            let key=format!("{}.js",&drawings.carrier[1..]);
            wire::bytes(&mut answer,key.as_bytes());
            wire::bytes(&mut answer,&assets[&key]);
            println!("emit\t{}\t{}\t\t0\t{}",t as u8,hex(&input),hex(&answer));
            // publication-files: the same read into maps the caller already
            // holds, one stale carrier path among them.
            let mut inputs=BTreeMap::from([("a".to_string(),b"x".to_vec()),("paint.wasm".to_string(),b"old".to_vec()),("zz".to_string(),vec![])]);
            let mut held=BTreeMap::from([("drawers/".to_string(),b"d".to_vec()),(key.clone(),b"stale".to_vec()),("zzz".to_string(),b"z".to_vec())]);
            let (before_inputs,before_assets)=(inputs.clone(),flat(&held));
            let again=Drawings::read(Some(&manifest),&plan,&map,&app,&mut inputs,&mut held,t,&mut |path|path.canonicalize()).unwrap();
            let mut published=vec![];
            wire::bytes(&mut published,again.carrier.as_bytes());
            wire::bytes(&mut published,&table);
            published.extend(flat(&held));
            println!("assets\t{}\t{}\t{}\t0\t{}",t as u8,hex(&input),hex(&before_assets),hex(&published));
            let mut state=before_inputs.clone();
            for (k,v) in &inputs {
                if before_inputs.get(k)==Some(v) { continue }
                let before=flat(&state);
                state.insert(k.clone(),v.clone());
                println!("input\t0\t{}\t{}\t0\t{}\t{}",hex(&before),hex(k.as_bytes()),hex(&flat(&state)),hex(v));
            }
            assert_eq!(state,inputs);
            println!("runtime\t0\t{}\t\t0\t{}",hex(drawings.carrier.as_bytes()),hex(runtime(&drawings).as_bytes()));
        }
    }
    // Reach the original early return before path resolution.
    std::fs::write(&entry, "component App:\n  view:\n    canvas surface=d(1)\n").unwrap();
    let (plan, map) = contract::compile_path_mapped_with_omissions(&entry, false).unwrap();
    for row in [
        serde_json::json!({"wasm":"a.wasm","args":[],"memory_pages":1}),
        serde_json::json!({"args":null}),
        serde_json::json!({"memory_pages":1}),
    ] {
        let flags =
            u32::from(row.get("args").is_some()) | (u32::from(row["wasm"].is_string()) << 1);
        let manifest = serde_json::json!({"d":row});
        let err = Drawings::read(
            Some(&manifest),
            &plan,
            &map,
            &app,
            &mut BTreeMap::new(),
            &mut BTreeMap::new(),
            Transport::Worker,
            &mut |_| panic!("unexpected resolution"),
        )
        .err()
        .unwrap();
        println!("request\t1\t64\t\t{flags}\t{}", hex(err.as_bytes()));
    }
    // Step 0: a manifest that is not an object is refused before any row;
    // an object passes (sweep survivor projection.lsrk:75).
    for (manifest, object) in [(serde_json::json!([1]), 0), (serde_json::json!(null), 0), (serde_json::json!({}), 1)] {
        let err = Drawings::read(Some(&manifest), &plan, &map, &app, &mut BTreeMap::new(), &mut BTreeMap::new(),
            Transport::Worker, &mut |_| panic!("unexpected resolution")).err().unwrap_or_default();
        println!("request\t0\t\t\t{object}\t{}", hex(err.as_bytes()));
    }
    // Step 3: memory_pages is read after the file (sweep survivor
    // projection.lsrk:91). The fourth column is the page count K receives,
    // 0 when the field is absent or not an unsigned integer.
    for (pages, value) in [(0u64, serde_json::json!(0)), (65537, serde_json::json!(65537)), (0, serde_json::json!("1")),
                           (1, serde_json::json!(1)), (65536, serde_json::json!(65536))] {
        let manifest = serde_json::json!({"d":{"wasm":"paint.wasm","memory_pages":value}});
        let err = Drawings::read(Some(&manifest), &plan, &map, &app, &mut BTreeMap::new(), &mut BTreeMap::new(),
            Transport::Worker, &mut |path| path.canonicalize()).err().unwrap_or_default();
        let step = if err.starts_with("Drawer d: declare") { err } else { String::new() };
        println!("request\t3\t64\t\t0\t{}\t{pages}", hex(step.as_bytes()));
    }
    for (app, file) in [
        ("/app", "/app/draw/a.wasm"),
        ("/app", "/app"),
        ("/app", "/app-x/a.wasm"),
        ("/app/x", "/app"),
        ("/app", "/other/app"),
        ("app", "/app"),
        ("", "a"),
        ("./app", "app/file"),
        ("/app/", "/app//./file"),
    ] {
        let root = Path::new(app);
        let target = Path::new(file);
        let status = if target.strip_prefix(root).is_ok() {
            2
        } else {
            0
        };
        println!(
            "path\t0\t{}\t{}\t{status}\t",
            hex(&wire::components(root)),
            hex(&wire::components(target))
        );
    }
    for url in ["", "</script>-->\u{2028}\u{2029}\nλ\\\""] {
        let drawings = Drawings {
            carrier: url.into(),
            ..Drawings::default()
        };
        println!(
            "runtime\t0\t{}\t\t0\t{}",
            hex(url.as_bytes()),
            hex(runtime(&drawings).as_bytes())
        );
    }
    for (site, index, expr, children) in [
        (0u64, 1, vec![], "[]"),
        (u32::MAX as u64, 0, vec![], "[]"),
        (1u64 << 32, 0, vec![], "[]"),
        (u64::MAX, 1, vec!["x"], "[]"),
        (19, 0, vec!["x", "λ(3)", "4"], "mount(x)"),
    ] {
        let mut input = vec![];
        for arg in &expr {
            wire::bytes(&mut input, arg.as_bytes());
        }
        let args = expr.join(",");
        let expected = include!(concat!(env!("TMPDIR"), "/children.rs"));
        println!(
            "children\t{site}\t{}\t{}\t{index}\t{}",
            hex(&input),
            hex(children.as_bytes()),
            hex(expected.as_bytes())
        );
    }
}

// The flat list of shared/adapter/file_map.rs: path and content, each
// with a u32 little-endian length, in map order.
fn flat(files:&BTreeMap<String,Vec<u8>>)->Vec<u8>{
    let mut out=Vec::new();
    for (path,content) in files {
        out.extend((path.len() as u32).to_le_bytes());
        out.extend(path.as_bytes());
        out.extend((content.len() as u32).to_le_bytes());
        out.extend(content);
    }
    out
}

// json-value: Drawings::read's reads of the manifest Value, answered by
// serde_json itself, over to_vec of each Value.
pub fn manifests() {
    use crate::{hex, wire};
    use serde_json::{json, Value};
    let mut values = vec![
        Value::Null, json!(true), json!(1), json!(-1), json!(1.5), json!("x"), json!([]), json!([{"wasm":"a"}]),
        json!({}), json!({"d":{"wasm":"d.wasm","memory_pages":1}}),
    ];
    let names = ["", "d", "q\"\\", "\u{1}\n", "é", "\u{10ffff}", "wasm"];
    let fields: Vec<(&str, Value)> = vec![
        ("wasm", json!("a.wasm")), ("wasm", json!("")), ("wasm", json!("é\"\\\n\u{0}\u{10ffff}")),
        ("wasm", json!(1)), ("wasm", Value::Null), ("wasm", json!([])), ("wasm", json!({"x":1})),
        ("memory_pages", json!(0)), ("memory_pages", json!(1)), ("memory_pages", json!(65536)),
        ("memory_pages", json!(65537)), ("memory_pages", json!(4294967296u64)), ("memory_pages", json!(u64::MAX)),
        ("memory_pages", json!(-1)), ("memory_pages", json!(i64::MIN)), ("memory_pages", json!(1.0)),
        ("memory_pages", json!(1e300)), ("memory_pages", json!("1")), ("memory_pages", Value::Null),
        ("args", Value::Null), ("args", json!([])), ("args", json!(false)), ("args", json!({"a":[1,{"b":null}]})),
        ("wasmx", json!("b.wasm")), ("Wasm", json!("c")), ("memory_page", json!(2)), ("", json!([[[]]])),
    ];
    for (i, name) in names.iter().enumerate() {
        let mut row = serde_json::Map::new();
        for (j, (k, v)) in fields.iter().enumerate() {
            if (i + j) % 3 != 0 { row.insert((*k).into(), v.clone()); }
        }
        let mut top = serde_json::Map::new();
        top.insert((*name).into(), Value::Object(row));
        top.insert(format!("{name}!"), fields[i % fields.len()].1.clone());
        values.push(Value::Object(top));
    }
    for (k, v) in &fields {
        values.push(json!({"d": {*k: v.clone()}, "e": [{*k: v.clone()}]}));
    }
    for value in &values {
        let text = serde_json::to_vec(value).unwrap();
        let (object, mut keys) = (value.as_object(), vec![]);
        for key in object.into_iter().flat_map(|o| o.keys()) { wire::bytes(&mut keys, key.as_bytes()); }
        println!("manifest\t0\t{}\t\t{}\t{}", hex(&text), object.is_some() as u8, hex(&keys));
        let Some(rows) = object else { continue };
        let mut asked: Vec<String> = rows.keys().cloned().collect();
        asked.extend(["absent".to_string(), String::new()]);
        for name in asked {
            let row = rows.get(&name).unwrap_or(&Value::Null);
            let flags = row.get("args").is_some() as u32 | (row["wasm"].as_str().is_some() as u32) << 1;
            let pages = row["memory_pages"].as_u64().unwrap_or(0);
            let path = row["wasm"].as_str().unwrap_or("");
            println!("manifest\t1\t{}\t{}\t{flags},{},{}\t{}", hex(&text), hex(name.as_bytes()),
                pages as u32, (pages >> 32) as u32, hex(path.as_bytes()));
        }
    }
}
