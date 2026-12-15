use exact_tui_stub::wire;

fn table(name: &str, values: &[u32]) {
    println!(
        "\tvar {name}: FixedArray[u32, {}]=fixed_new()",
        values.len().max(1)
    );
    for (i, n) in values.iter().enumerate() {
        println!("\t{name}[{i}]={n}");
    }
}

fn signatures() {
    let src = include_str!("../tests/tui_integration.rs");
    let fixtures = src.split("let contract_src = r#\"").skip(1);
    for (id, fragment) in fixtures.enumerate() {
        let contract = fragment.split_once("\"#;").unwrap().0;
        let path = std::env::temp_dir().join(format!("oracle-signature-{id}.contract"));
        std::fs::write(&path, contract).unwrap();
        let plan = contract::compile_path_terminal(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        let mut names = String::new();
        let mut rows = Vec::new();
        let mut keys = vec!["", "unknown", "get", "getFeed\0", "é"];
        for row in plan.sources.iter() {
            let name = plan.str(row.name);
            keys.push(name);
            names.push_str(name);
            rows.extend([
                names.len() as u32,
                row.params.start,
                row.params.len,
                row.ty.0,
            ]);
        }
        let params: Vec<_> = plan.source_params.iter().map(|p| p.ty.0).collect();
        println!("pub fn test_tui_signature_{id}() -> bool:");
        table("rows", &rows);
        table("params", &params);
        for (i, s) in keys.into_iter().enumerate() {
            let mut answer = Vec::new();
            if let Some((args, result)) = wire::source_signature(&plan, s) {
                answer.push(result.0);
                answer.extend(args.iter().map(|t| t.0));
            }
            table(&format!("ans{i}"), &answer);
            println!(
                "\tif not tui_signature_case(names: {},rows: rows.as_slice(),params: params.as_slice().take({}),key: {},want: ans{i}.as_slice().take({})): return false",
                bytes(&names),
                params.len(),
                bytes(s),
                answer.len()
            );
        }
        println!("\treturn true");
    }
}

use exact_terminal::{SurfaceFrame, SurfaceStore};
use exact_tui_stub::surface_js;

fn jsnum(n: f64) -> String {
    if n == f64::INFINITY {
        return "Infinity".into();
    }
    if n == f64::NEG_INFINITY {
        return "-Infinity".into();
    }
    n.to_string()
}

fn frames() {
    let store = Arc::new(SurfaceStore::new());
    let mut vm = Vm::new(VmConfig {
        lockdown: false,
        ..VmConfig::default()
    })
    .unwrap();
    surface_js::install_surface_tui_api(&mut vm, store.clone(), Arc::new(|| {})).unwrap();
    let src = include_str!("../tests/tui_integration.rs");
    let id = src
        .split_once("const video = tui.surface(\"")
        .unwrap()
        .1
        .split('"')
        .next()
        .unwrap();
    script(
        &mut vm,
        &format!("globalThis.videoHandle=tui.surface('{id}');"),
    );
    let mut cases = Vec::new();
    for fmt in ["rgb24", "rgb", "rgba32", "rgba", "RGBA", "", "雪"] {
        cases.push((5, 1.0, 1.0, 4, Some(fmt), None, None));
    }
    for mode in [
        "sextant",
        "sextants",
        "halfblock",
        "half-block",
        "blocks",
        "quadrant",
        "quadrants",
        "braille",
        "ascii",
        "shape",
        "shapes",
        "ansi",
        "mosaic",
        "art",
        "artistic",
        "bogus",
        "",
    ] {
        cases.push((5, 1.0, 1.0, 3, None, Some(mode), None));
    }
    for fit in ["contain", "cover", "stretch", "bad", ""] {
        cases.push((5, 1.0, 1.0, 3, None, None, Some(fit)));
    }
    cases.extend([
        (5, 0.0, 0.0, 0, Some("bad"), Some("wrong"), Some("invalid")),
        (5, 0.0, 0.0, 0, Some("rgb"), Some("wrong"), Some("invalid")),
        (
            5,
            2.0,
            1.5,
            8,
            Some("rgba32"),
            Some("ascii"),
            Some("stretch"),
        ),
        (
            5,
            2.0,
            1.5,
            7,
            Some("rgba32"),
            Some("ascii"),
            Some("stretch"),
        ),
        (5, 2.0, 1.0, 5, None, None, None),
        (5, 1.0, 0.0, 0, None, None, None),
        (5, -1.0, 1.0, 0, None, None, None),
        (5, f64::INFINITY, 1.0, 1, None, None, None),
        (5, 4294967295.0, 4294967295.0, 1, None, None, None),
        (6, 2.0, 1.0, 24, None, None, None),
        (6, 2.0, 1.0, 23, None, None, None),
        (6, -1.0, 1.0, 0, None, None, None),
        (6, 2.9, 1.1, 25, None, None, None),
        (6, f64::NAN, 1.0, 0, None, None, None),
        (6, 9223372036854775808.0, 1.0, 1, None, None, None),
        (6, f64::INFINITY, 2.0, 1, None, None, None),
    ]);
    for (i, (op, w, h, count, fmt, mode, fit)) in cases.into_iter().enumerate() {
        if i % 10 == 0 {
            println!("pub fn test_tui_frames_{}() -> bool:", i / 10);
        }
        let method = if op == 5 {
            "presentPixels"
        } else {
            "presentCells"
        };
        let mut opts = String::new();
        let mut mask = 0;
        for (k, v, bit) in [("format", fmt, 1), ("mode", mode, 2), ("fit", fit, 4)] {
            if let Some(v) = v {
                opts.push_str(&format!("{k}:'{v}',"));
                mask |= bit;
            }
        }
        let before = store.generation();
        script(
            &mut vm,
            &format!(
                "globalThis.err='';try{{videoHandle.{method}({},{},new Uint8Array({count}),{{{opts}}})}}catch(e){{globalThis.err=e.message}}",
                jsnum(w),
                jsnum(h)
            ),
        );
        let v = vm.get_global("err");
        let err = ibex_vm::coerce::to_string_val(&mut vm, v).unwrap();
        let (width, height, f, m, s) = if err.is_empty() {
            assert_eq!(store.generation(), before + 1);
            match store.get_frame(id).unwrap().as_ref() {
                SurfaceFrame::Pixels(p) => (
                    p.width as u64,
                    p.height as u64,
                    p.format as u32 + 1,
                    p.mode as u32 + 1,
                    p.fit as u32 + 1,
                ),
                SurfaceFrame::Cells(c) => (c.cols as u64, c.rows as u64, 1, 1, 1),
            }
        } else {
            assert_eq!(before, store.generation());
            (0, 0, 0, 0, 0)
        };
        println!(
            "\tif not tui_frames_case(op: {op},w: {},h: {},count: {count},mask: {mask},fmt: {},mode: {},fit: {},width: {width},height: {height},f: {f},m: {m},s: {s},err: {}): return false",
            w.to_bits(),
            h.to_bits(),
            bytes(fmt.unwrap_or("")),
            bytes(mode.unwrap_or("")),
            bytes(fit.unwrap_or("")),
            bytes(&err)
        );
        if i % 10 == 9 {
            println!("\treturn true");
        }
    }
    println!("\treturn true");
    println!("pub fn test_tui_frames_mount() -> bool:");
    for mount in [0, 1] {
        if mount == 1 {
            store.sync_layout(&[(id.into(), 1, 12, 8)]);
        }
        for n in [
            0.0,
            -0.0,
            0.75,
            1.0,
            1.5,
            2.0,
            -1.0,
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            1e30,
        ] {
            let before = store.generation();
            script(
                &mut vm,
                &format!(
                    "videoHandle.presentCells(1,1,new ArrayBuffer(12),{{mountGen:{}}});",
                    jsnum(n)
                ),
            );
            println!(
                "\tif not tui_frames_mount(bits: {},mount: {mount},accepted: {}): return false",
                n.to_bits(),
                store.generation() != before
            );
        }
    }
    println!("\treturn true");
    surface_js::clear_surface_tui_api();
}
