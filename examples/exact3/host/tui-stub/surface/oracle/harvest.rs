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

fn session_trace() {
    use std::sync::atomic::{AtomicU64, Ordering};
    let store = Arc::new(SurfaceStore::new());
    let wakes = Arc::new(AtomicU64::new(0));
    let count = wakes.clone();
    let mut vm = Vm::new(VmConfig {
        lockdown: false,
        ..VmConfig::default()
    })
    .unwrap();
    let logs = Mutex::new(Vec::new());
    surface_js::install_surface_tui_api(
        &mut vm,
        store.clone(),
        Arc::new(move || {
            count.fetch_add(1, Ordering::Relaxed);
        }),
    )
    .unwrap();
    println!("pub fn test_tui_session_events() -> bool:");
    println!("\tvar state: FixedArray[u64, 2]=fixed_new()");
    println!("\tvar keys: FixedArray[u64, 12]=fixed_new()");
    println!("\tvar tokens: FixedArray[u32, 12]=fixed_new()");
    println!("\tvar n: u32=0");
    let steps = [
        (0, 1, 0),
        (3, 1, 0),
        (3, 1, 0),
        (2, 1, 0),
        (8, 2, 0),
        (9, 3, 0),
        (5, 0, 0),
        (0, 2, 1),
        (2, 4, 0),
        (8, 5, 0),
        (9, 6, 0),
        (5, 0, 0),
        (6, 0, 0),
        (7, 0, 0),
        (32, 0, 0),
        (38, 0, 0),
        (39, 0, 0),
        (11, 1, 0),
        (32, 0, 0),
        (38, 0, 0),
        (39, 0, 0),
        (0, 2, 0),
        (6, 0, 0),
        (7, 0, 0),
        (7, 0, 0),
        (8, 7, 0),
        (38, 0, 0),
        (11, 1, 0),
        (11, 2, 0),
        (32, 0, 0),
        (38, 0, 0),
        (39, 0, 0),
    ];
    for (op, x, y) in steps {
        script(&mut vm, "globalThis.observed=0;globalThis.ack=null;");
        let before = store.generation();
        let wake = wakes.load(Ordering::Relaxed);
        match op {
            0 => surface_js::set_surface_reload_state(x, y != 0),
            3 => script(&mut vm, "globalThis.panel=tui.surface('video');"),
            2 | 8 | 9 => {
                let name = match op {
                    2 => "tui.onCapabilitiesChange",
                    8 => "panel.onResize",
                    _ => "panel.onFramePresented",
                };
                script(
                    &mut vm,
                    &format!("{name}(()=>{{globalThis.observed=globalThis.observed*10+{x};}});"),
                );
            }
            5 => script(
                &mut vm,
                "globalThis.ack=panel.presentPixels(1,1,new Uint8Array(3));",
            ),
            6 => script(
                &mut vm,
                "globalThis.ack=panel.presentCells(1,1,new Uint8Array(12));",
            ),
            7 => script(&mut vm, "panel.clear();"),
            11 => surface_js::dispose_surface_listeners_for_gen(&mut vm, x),
            32 => surface_js::dispatch_capabilities_changed(&mut vm, Default::default(), &logs),
            38 => surface_js::dispatch_surfaces_changed(
                &mut vm,
                &[("video".into(), Default::default())],
                &logs,
            ),
            39 => surface_js::dispatch_surfaces_presented(
                &mut vm,
                &[("video".into(), Default::default())],
                &logs,
            ),
            _ => unreachable!(),
        }
        let seen = vm.get_global("observed").as_f64().unwrap() as u64;
        let after = store.generation();
        let woke = wakes.load(Ordering::Relaxed) - wake;
        script(
            &mut vm,
            "globalThis.stagedAck=ack!==null && ack.dropped && ack.submittedGen===0 && ack.presentedGen===0 && ack.lastFlushMs===0;",
        );
        let dropped = vm.get_global("stagedAck").as_bool().unwrap();
        println!(
            "\tif not tui_session_event(edit state: state.as_mut_slice(),edit keys: keys.as_mut_slice(),edit tokens: tokens.as_mut_slice(),edit n:,op: {op},x: {x},y: {y},before: {before},after: {after},woke: {woke},seen: {seen},dropped: {dropped}): return false"
        );
    }
    script(&mut vm, "panel.onResize(()=>{})();");
    assert!(logs.into_inner().unwrap().is_empty());
    println!("\treturn true");
    println!("pub fn test_tui_session_validation() -> bool:");
    for (op, expr) in [
        (2, "tui.onCapabilitiesChange(null)"),
        (3, "tui.surface('')"),
        (4, "panel.geometry.call(null)"),
        (8, "panel.onResize(0)"),
        (9, "panel.onFramePresented()"),
        (20, "panel.presentPixels(0,0,[])"),
    ] {
        script(
            &mut vm,
            &format!("globalThis.err='';try{{{expr}}}catch(e){{globalThis.err=e.message}}"),
        );
        let v = vm.get_global("err");
        let s = ibex_vm::coerce::to_string_val(&mut vm, v).unwrap();
        assert!(!s.is_empty(), "{op}");
        println!(
            "\tif not tui_session_error(op: {op},want: {}): return false",
            bytes(&s)
        );
    }
    println!("\treturn true");
    surface_js::clear_surface_tui_api();
}

fn binary(v: &[u8]) -> String {
    let literal: String = v.iter().map(|b| format!("\\x{b:02x}")).collect();
    format!("b\"{literal}\"")
}

fn conversions() {
    use exact_plan::{TypeKind, TypesId, Value as V, builder::PlanBuilder};
    let mut b = PlanBuilder::new(0, 0);
    let num = b.primitive(TypeKind::Number);
    let boolean = b.primitive(TypeKind::Bool);
    let string = b.primitive(TypeKind::String);
    let unit = b.primitive(TypeKind::Unit);
    let opt = b.option(num);
    let list = b.list(num);
    let record = b.record("Entry", &[("a", num), ("β", boolean)]);
    let mut deep = num;
    for _ in 0..64 {
        deep = b.option(deep)
    }
    let over = b.option(deep);
    let plan = b.plan();
    let mut vm = Vm::new(VmConfig {
        lockdown: false,
        ..VmConfig::default()
    })
    .unwrap();
    // Also cross the page boundary in the joint crate harness.
    let large = V::str(&("a".repeat(65535)+"雪")).to_bytes();
    let js = wire::decode_call_args_to_js(&mut vm,plan,&[string],&large).unwrap();
    assert_eq!(wire::encode_js_result_to_plan_bytes(&mut vm,plan,js[0],string).unwrap(),large);
    let fields = V::record(vec![V::Number(12.0), V::Bool(true)]);
    let text = "a🚆\0雪\nlong enough for heap";
    let args = [
        V::Number(-0.0),
        V::Bool(true),
        V::str(text),
        V::Unit,
        V::Option(None),
        V::Option(Some(std::rc::Rc::new(V::Number(5.5)))),
        V::list(vec![V::Number(12.0)]),
        fields,
        V::str("hi"),
    ];
    let ids = [
        num,
        boolean,
        string,
        unit,
        opt,
        list,
        record,
        TypesId(u32::MAX),
    ];
    for (kind, &ty) in ids.iter().enumerate() {
        println!("pub fn test_tui_conversion_arg_{kind}() -> bool:");
        for v in &args {
            let tag = v.to_bytes()[0];
            let buf = V::list(vec![v.clone()]).to_bytes();
            let saved = vm.roots.handles.len();
            let got = wire::decode_call_args_to_js(&mut vm, plan, &[ty], &buf);
            assert_eq!(saved, vm.roots.handles.len());
            let code = match got {
                Ok(items) => {
                    assert_eq!(items.len(), 1);
                    let back =
                        wire::encode_js_result_to_plan_bytes(&mut vm, plan, items[0], ty).unwrap();
                    assert_eq!(back, v.to_bytes());
                    back[0]
                }
                Err(e) if e.starts_with("plan arg type mismatch: expected ") => 15,
                Err(e) if e == "unknown type id 4294967295" => 12,
                Err(e) => panic!("{e}"),
            };
            println!(
                "\tif not tui_conversion_gate(reply: false,depth: 0,kind: {kind},tag: {tag},bits: 0,want: {code}): return false"
            );
        }
        println!("\treturn true");
    }
    use ibex_value::Value as J;
    let ptr = vm.alloc_str(text).unwrap();
    let root = vm.push_root(J::from_string(ptr));
    let samples = [
        (0, J::from_f64(-0.0), 0, ""),
        (0, J::from_f64(9.25), 0, ""),
        (0, J::from_f64(f64::INFINITY), 0, ""),
        (0, J::from_f64(f64::NEG_INFINITY), 0, ""),
        (0, J::from_f64(f64::NAN), 0, ""),
        (0, J::NULL, 3, ""),
        (1, J::from_bool(true), 1, ""),
        (1, J::from_bool(false), 1, ""),
        (1, J::NULL, 3, ""),
        (2, J::from_f64(42.0), 0, "42"),
        (2, J::NULL, 3, "null"),
        (2, vm.root_at(root), 2, text),
        (3, J::from_f64(3.0), 0, ""),
        (4, J::NULL, 3, ""),
        (4, J::UNDEFINED, 4, ""),
        (4, J::from_f64(-9.0), 0, ""),
        (5, J::NULL, 3, ""),
        (6, J::NULL, 3, ""),
        (7, J::NULL, 3, ""),
    ];
    println!("pub fn test_tui_conversion_scalar() -> bool:");
    for (kind, val, tag, s) in samples {
        let saved = vm.roots.handles.len();
        let reply = wire::encode_js_result_to_plan_bytes(&mut vm, plan, val, ids[kind]);
        assert_eq!(saved, vm.roots.handles.len());
        let bits = val
            .as_f64()
            .map(f64::to_bits)
            .unwrap_or_else(|| u64::from(val.as_bool().unwrap_or(false)));
        match reply {
            Ok(data) => println!(
                "\tif not tui_conversion_scalar(kind: {kind},tag: {tag},bits: {bits},text: {},want: {}): return false",
                bytes(s),
                binary(&data)
            ),
            Err(e) => {
                let status = match e.as_str() {
                    "unknown type id 4294967295" => 12,
                    "expected number, got null" => 16,
                    "non-finite number in reply" => 17,
                    "expected boolean, got null" => 18,
                    "expected array, got null" => 19,
                    "expected object, got null" => 20,
                    _ => panic!("{e}"),
                };
                println!(
                    "\tif not tui_conversion_gate(reply: true,depth: 0,kind: {kind},tag: {tag},bits: {bits},want: {status}): return false"
                );
            }
        }
    }
    vm.pop_roots(root);
    println!("\treturn true");
    println!("pub fn test_tui_conversion_containers() -> bool:");
    for (kind, ty, val) in [
        (5, list, V::list(vec![])),
        (5, list, V::list(vec![V::Number(12.0), V::Number(-1.0)])),
        (6, record, args[7].clone()),
    ] {
        let raw = V::list(vec![val]).to_bytes();
        let values = wire::decode_call_args_to_js(&mut vm, plan, &[ty], &raw).unwrap();
        let reply = wire::encode_js_result_to_plan_bytes(&mut vm, plan, values[0], ty).unwrap();
        println!(
            "\tif not tui_conversion_pair(kind: {kind},count: {},want: {}): return false",
            if reply.len() == 5 { 0 } else { 2 },
            binary(&reply)
        );
    }
    let val = J::from_f64(1.0);
    let reply = wire::encode_js_result_to_plan_bytes(&mut vm, plan, val, deep).unwrap();
    println!(
        "\tif not tui_conversion_deep(want: {}): return false",
        binary(&reply)
    );
    assert_eq!(
        wire::encode_js_result_to_plan_bytes(&mut vm, plan, val, over).unwrap_err(),
        "reply nesting depth exceeded"
    );
    println!(
        "\tif not tui_conversion_gate(reply: true,depth: 65,kind: 0,tag: 0,bits: 0,want: 11): return false"
    );
    for ty in [record, list] {
        let val = if ty == record {
            V::record(vec![V::Number(2.0)])
        } else {
            V::list(vec![V::Bool(true)])
        };
        let saved = vm.roots.handles.len();
        let bytes = V::list(vec![val]).to_bytes();
        let result = wire::decode_call_args_to_js(&mut vm, plan, &[ty], &bytes);
        if ty == record {
            let e = wire::encode_js_result_to_plan_bytes(&mut vm, plan, result.unwrap()[0], ty)
                .unwrap_err();
            assert!(e.starts_with(".β: expected boolean, got "), "{e}");
        } else {
            assert!(result.err().unwrap().starts_with("plan arg type mismatch:"));
        }
        assert_eq!(saved, vm.roots.handles.len());
    }
    println!("\treturn true");
}
fn surface_keys() {
    let store = Arc::new(SurfaceStore::new());
    let mut vm = Vm::new(VmConfig {
        lockdown: false,
        ..VmConfig::default()
    })
    .unwrap();
    surface_js::install_surface_tui_api(&mut vm, store, Arc::new(|| {})).unwrap();
    script(&mut vm, "globalThis.panel=tui.surface('panel');");
    println!("pub fn test_tui_properties_keys() -> bool:");
    for (i, expr) in [
        "tui",
        "panel",
        "tui.capabilities()",
        "panel.geometry()",
        "panel.presentPixels(1,1,new Uint8Array(3))",
    ]
    .iter()
    .enumerate()
    {
        script(
            &mut vm,
            &format!("globalThis.keys=Object.keys({expr}).join(',');"),
        );
        let keys = vm.get_global("keys");
        let s = ibex_vm::coerce::to_string_val(&mut vm, keys).unwrap();
        println!(
            "\tif not tui_properties_case(group: {},want: {}): return false",
            i + 1,
            bytes(&s)
        );
    }
    println!("\treturn true");
    surface_js::clear_surface_tui_api();
}

fn argument_vectors() {
    use exact_plan::Value as V;
    let mut inputs = vec![
        (vec![], 1),
        (vec![255], 0),
        (vec![0, 1], 1),
        (vec![1, 255], 1),
        (vec![2, 1, 0, 0, 0, 255], 1),
        (vec![3, 4, 255], 1),
        (vec![4], 1),
        (vec![5, 3], 0),
        (vec![5, 3], 1),
        (vec![5; 65], 1),
        (vec![6, 0, 0, 0, 0], 0),
        (vec![6, 0, 0, 0, 0], 1),
        (vec![6, 1, 0, 0, 0, 3], 2),
        (vec![7, 255, 255, 255, 255], 1),
        (vec![6, 0, 0, 0, 4], 0),
        (vec![6, 1, 0, 0, 4], 1),
        (vec![2, 3, 0, 0, 0, b'a'], 1),
        (vec![7, 1, 0, 0, 0, 5, 0], 1),
        (vec![5, 42], 1),
        (V::Number(-0.0).to_bytes(), 1),
        (V::Number(f64::INFINITY).to_bytes(), 1),
        (V::Number(f64::NAN).to_bytes(), 1),
        (V::str("a🚆雪\0").to_bytes(), 1),
        (V::str("").to_bytes(), 1),
        (V::str("és").to_bytes(), 0),
        (
            V::list(vec![V::record(vec![]), V::list(vec![]), V::Unit]).to_bytes(),
            3,
        ),
        (
            V::list(vec![
                V::str("first"),
                V::record(vec![
                    V::list(vec![V::Bool(true), V::Bool(false)]),
                    V::Number(-1.5),
                ]),
                V::str("a much longer text here"),
                V::str("last"),
            ])
            .to_bytes(),
            4,
        ),
    ];
    let mut deep = vec![5; 64];
    deep.push(3);
    inputs.push((deep, 1));
    let mut vm = Vm::new(VmConfig::default()).unwrap();
    let mut builder = exact_plan::builder::PlanBuilder::new(0, 0);
    let unit = builder.primitive(exact_plan::TypeKind::Unit);
    println!("pub fn test_tui_args_decode() -> bool:");
    for (input, arity) in inputs {
        let expected = arg_answer(&input, arity);
        let saved = vm.roots.handles.len();
        let reply = wire::decode_call_args_to_js(
            &mut vm,
            builder.plan(),
            &vec![unit; arity as usize],
            &input,
        );
        assert_eq!(saved, vm.roots.handles.len());
        let reply = match reply {
            Ok(v) => format!("ok:{}", v.len()),
            Err(e) => e,
        };
        let blob: Vec<_> = expected
            .heads
            .iter()
            .zip(&expected.data)
            .flat_map(|(&a, &b)| a.to_le_bytes().into_iter().chain(b.to_le_bytes()))
            .collect();
        let [pos, x, y, n] = expected.progress;
        println!("\t// VM answer in UTF-8 bytes {}", bytes(&reply));
        println!(
            "\tif not tui_args_case(raw: {},arity: {arity},code: {},pos: {pos},x: {x},y: {y},n: {n},nodes: {},text: {}): return false",
            binary(&input),
            expected.code,
            binary(&blob),
            binary(&expected.text)
        );
    }
    println!("\treturn true");
}
