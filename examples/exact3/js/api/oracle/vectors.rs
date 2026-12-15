use exact_js_api::*;
fn main() {
    extra();
    let mut names: Vec<_> = EXECUTION_MODE_GLOBALS.iter().map(|r| r.name).collect();
    names.extend(["", "url", "process\x00", "é", "clear"]);
    for (i, name) in names.iter().enumerate() {
        println!("\n@export_abi\npub fn test_ja_mode_{i}() -> bool:\n\tfacets no_gc, fuel");
        let text: String = name.bytes().map(|b| format!("\\x{b:02x}")).collect();
        if i < EXECUTION_MODE_GLOBALS.len() {
            let row = EXECUTION_MODE_GLOBALS[i];
            let policy = [
                row.stateless,
                row.actor,
                row.build_bake,
                row.driven_verify_stateless,
                row.driven_verify_actor,
            ]
            .iter()
            .enumerate()
            .fold(0u64, |x, (i, v)| x | ((*v as u64) << (8 * i)));
            println!("\tif ja_policy({i})!={policy}: return false");
            for (index, scrub) in [(i, false)].into_iter().chain(
                SCRUBBED_WEB_WORKER_GLOBALS
                    .iter()
                    .position(|s| s == name)
                    .map(|p| (p, true)),
            ) {
                println!(
                    "\tvar buf{scrub}: FixedArray[u8, 24]=fixed_new()\n\tif ja_name(row: {index}, scrub: {scrub}, edit dst: buf{scrub}.as_mut_slice())!={}: return false",
                    name.len()
                );
                for (j, b) in name.bytes().enumerate() {
                    println!("\tif buf{scrub}[{j}]!={b}: return false");
                }
            }
        }
        use ExecutionMode::*;
        for mode in [StatelessCall, StatefulActor, BuildBake, DrivenVerify] {
            for actor in [false, true] {
                println!(
                    "\tif ja_global_access(name: b\"{text}\", mode: {}, actor: {actor})!={}: return false",
                    mode as u32,
                    global_access(name, mode, actor) as u32
                );
            }
        }
        println!("\treturn true");
    }
}
fn lit(b: &[u8]) -> String {
    format!(
        "b\"{}\"",
        b.iter().map(|x| format!("\\x{x:02x}")).collect::<String>()
    )
}
fn start(label: &str) {
    println!("\n@export_abi\npub fn test_ja_{label}() -> bool:\n\tfacets no_gc, fuel");
}
fn extra() {
    use RuntimeFault::*;
    let d = EngineConfig::default();
    start("config");
    for (i, x) in [
        d.memory_limit_bytes as u64,
        d.runaway_timeout_ms,
        d.max_stack_bytes as u64,
        d.disable_eval as u64,
        d.freeze_intrinsics as u64,
        d.agent_seed.is_some() as u64,
    ]
    .iter()
    .enumerate()
    {
        println!("\tif ja_defaults({i})!={x}: return false");
    }
    println!("\treturn true");
    let text = "Δ\0🙂";
    for (i, f) in [
        MemoryLimitExceeded {
            limit_bytes: 16 << 20,
        },
        TurnTimeout {
            timeout_ms: u64::MAX,
        },
        ForbiddenGlobal { name: text.into() },
        UnsettledMicrotask {
            detail: text.into(),
        },
        RuntimeError {
            detail: text.into(),
        },
        EngineRetired {
            prior_fault: text.into(),
        },
        InvalidBytecode {
            detail: text.into(),
        },
        UnknownExport { name: text.into() },
        BadArguments {
            detail: text.into(),
        },
    ]
    .iter()
    .enumerate()
    {
        let tag = i + 1;
        start(&format!("fault_{tag}"));
        let failure = f.to_call_failure("echo");
        println!(
            "\tif ja_retires({tag})!={}: return false\n\tif ja_kind({tag})!={}: return false",
            f.retires_vm(),
            failure.kind as u32
        );
        let num = [16u64 << 20, u64::MAX].get(i).copied().unwrap_or(0);
        for (op, expected) in [f.prefix().to_string(), f.to_string(), failure.message]
            .iter()
            .enumerate()
        {
            println!(
                "\tvar b{op}: FixedArray[u8, 128]=fixed_new()\n\tif ja_render(op: {op}, tag: {tag}, number: {num}, source: b\"echo\", detail: {}, edit dst: b{op}.as_mut_slice())!={}: return false",
                lit(text.as_bytes()),
                expected.len()
            );
            println!(
                "\tif not ja_equal_result(got: b{op}.as_slice(), want: {}): return false",
                lit(expected.as_bytes())
            );
        }
        println!("\treturn true");
    }
    use exact_plan::Value;
    let v = Value::list(vec![Value::Number(42.0)]).to_bytes();
    let nested = Value::list(vec![
        Value::record(vec![Value::some(Value::str(text)), Value::Option(None)]),
        Value::Bool(true),
        Value::Unit,
    ])
    .to_bytes();
    let mut cases = vec![
        vec![],
        vec![255, 255],
        vec![7, 0, 0, 0, 0],
        vec![6, 1, 0, 0, 0, 8, 0, 0, 0, 0],
        vec![6],
        vec![3],
        v.clone(),
        Value::list(vec![]).to_bytes(),
        nested.clone(),
        Value::list(vec![Value::Number(f64::INFINITY)]).to_bytes(),
        vec![6, 1, 0, 0, 0, 2, 1, 0, 0, 0, 255],
        vec![6, 1, 0, 0, 0, 1, 2],
        vec![6, 0, 0, 0, 0, 3],
    ];
    for depth in [63, 64] {
        let mut x = Value::Unit;
        for _ in 0..depth {
            x = Value::some(x)
        }
        cases.push(Value::list(vec![x]).to_bytes());
    }
    let mut seed = 103u32;
    for _ in 0..16 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut x = v.clone();
        x[seed as usize % v.len()] ^= (seed >> 16) as u8;
        cases.push(x);
    }
    for (i, x) in cases.iter().enumerate() {
        start(&format!("decode_{i}"));
        println!(
            "\tvar nodes: FixedArray[u64, 160]=fixed_new()\n\tlet n=ja_decode(data: {}, edit nodes: nodes.as_mut_slice())",
            lit(x)
        );
        match decode_arg_list(x) {
            Err(e) => {
                println!("\tif n!=0: return false");
                if i == 0 {
                    let BadArguments { detail } = e else { panic!() };
                    println!(
                        "\tvar buf: FixedArray[u8, 64]=fixed_new()\n\tif ja_render(op: 3, tag: 9, number: 0, source: b\"\", detail: b\"\", edit dst: buf.as_mut_slice())!={}: return false\n\tif not ja_equal_result(got: buf.as_slice(), want: {}): return false",
                        detail.len(),
                        lit(detail.as_bytes())
                    );
                }
            }
            Ok(values) => {
                println!(
                    "\tif n==0 or nodes[0]!=6 or nodes[1]!={}: return false",
                    values.len()
                );
                if let [Value::Number(x)] = values.as_slice() {
                    println!(
                        "\tif n!=2 or nodes[2]!=0 or nodes[3]!={}: return false",
                        x.to_bits()
                    );
                }
                if x == &nested {
                    println!(
                        "\tif n!=7 or nodes[2]!=7 or nodes[3]!=2 or nodes[4]!=5 or nodes[6]!=2 or nodes[7]!={} or nodes[8]!=4 or nodes[10]!=1 or nodes[11]!=1 or nodes[12]!=3: return false",
                        ((text.len() as u64) << 32) | 16
                    );
                }
            }
        }
        println!("\treturn true");
    }
    trace();
}
use exact_engine_api::Call;
use std::collections::BTreeMap;
include!("stub.inc");
fn trace() {
    let mut generation = 0;
    let mut d = StatelessDispatcher::new(
        EngineConfig::default(),
        |cfg| {
            generation += 1;
            Ok(StubEngine {
                config: cfg.clone(),
                retired: false,
                fault_once: (generation == 1).then_some(RuntimeFault::MemoryLimitExceeded {
                    limit_bytes: 16 << 20,
                }),
            })
        },
        CompiledModule {
            name: "app.ts".into(),
            format: BytecodeFormat::QuickJsNg,
            bytes: vec![1, 2, 3],
        },
        BTreeMap::new(),
    )
    .unwrap();
    let v = Value::list(vec![Value::Number(42.0)]).to_bytes();
    start("turns");
    println!("\tvar s=ja_init()");
    for (i, (name, args)) in [
        ("echo", v.clone()),
        ("echo", v),
        ("missing", Value::list(vec![]).to_bytes()),
        ("echo", vec![255, 255]),
        ("echo", vec![6]),
    ]
    .into_iter()
    .enumerate()
    {
        let call = Call {
            capability: 7u64 + i.saturating_sub(1) as u64,
            target: "items".into(),
            source: name.into(),
            args,
        };
        let _reply = d.answer(&call);
        let r = d.records().last().unwrap();
        let tag = match r.fault {
            Some(RuntimeFault::MemoryLimitExceeded { .. }) => 1,
            Some(RuntimeFault::UnknownExport { .. }) => 8,
            Some(RuntimeFault::BadArguments { .. }) => 9,
            None => 0,
            _ => panic!(),
        };
        println!(
            "\tif not ja_turn(edit s:, args: {}, fault: {tag}): return false",
            lit(&call.args)
        );
        println!(
            "\tif s.fault!={tag} or s.crossings!={} or s.retired!={} or s.replacements!={} or ja_live(s:, reported: 1)!={}: return false",
            r.engine_crossings,
            r.vm_retired,
            d.replacements(),
            d.live_vm_count()
        );
    }
    println!("\treturn true");
}
