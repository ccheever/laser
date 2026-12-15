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
