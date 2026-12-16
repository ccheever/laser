fn engine_cases() {
    use exact_js_test262::{
        ibex3::{Ibex3, Ibex3Es2024},
        run::LIMITS,
        Engine, Limits,
    };
    for (es, name, p) in [
        (false, Ibex3.name(), Ibex3.profile()),
        (true, Ibex3Es2024.name(), Ibex3Es2024.profile()),
    ] {
        for (field, answer) in [
            name.into(),
            p.unsupported.join(" "),
            p.unsupported_prefixes.join(" "),
            p.refused_calls.join(" "),
        ]
        .iter()
        .enumerate()
        {
            println!("pub fn test_engine_{es}_{field}() -> bool:\n\tvar d: FixedArray[u8,1024]=fixed_new()\n\tlet n=t262_profile(es:{es},field:{field},edit dst:d.as_mut_slice())\n\treturn t262_eq(a:d.as_slice().take(n),b:{})",bytes(answer));
        }
    }
    for (runner, v) in [(false, Limits::default()), (true, LIMITS)] {
        println!("pub fn test_limits_{runner}() -> bool:\n\tvar d: FixedArray[u64,4]=fixed_new()\n\tif not t262_limits(runner:{runner},images:false,edit words:d.as_mut_slice()): return false\n\treturn d[0]=={} and d[1]=={} and d[2]=={} and d[3]=={}",v.heap_bytes,v.call_fuel,v.task_fuel,v.snapshot_holder_bytes);
    }
    for (i, s) in [
        "",
        "\x01",
        "\x01E",
        "\x01\x01a",
        "\x01E\x01error\x01!",
        "plain",
    ]
    .iter()
    .enumerate()
    {
        let (_, msg) = Ibex3.thrown(&(*s).into(), None);
        let n = if msg == *s {
            0
        } else {
            s.len() - msg.len() - 1
        };
        println!(
            "pub fn test_engine_throw_{i}() -> bool:\n\treturn t262_thrown({})=={n}",
            bytes(s)
        );
    }
}

fn compare_engine(s: &str, i: usize) {
    use exact_js_test262::{ibex3::Ibex3, Engine};
    let value = match i % 5 {
        0 => format!("\x01{s}\x01detail"),
        1 => format!("\x01E\x01{s}"),
        2 => format!("\x01{s}"),
        3 => format!("\x01\x01{s}"),
        _ => s.into(),
    };
    let want = Ibex3.thrown(&value.clone().into(), None);
    let end = ffi::t262_thrown(value.as_bytes()).unwrap() as usize;
    let actual = match end {
        0 => (None, value.clone()),
        1 => (None, value[2..].into()),
        _ => (Some(value[1..end].into()), value[end + 1..].into()),
    };
    assert_eq!(actual, want, "{value:?}");
}

fn door_cases(limit: usize) {
    use exact_js_test262::{ibex3::Realm, vm_api::*, JsRealm};
    struct NoHost;
    impl Host for NoHost {
        fn post(&mut self, _: RequestId, _: u32, _: Vec<HostArg>) {
            panic!()
        }
        fn call_sync(&mut self, _: u32, _: Vec<HostArg>) -> Result<HostValue, String> {
            panic!()
        }
    }
    fn check(tag: u32, name: &str, want: Refusal) {
        let mut code = [0u8; 32];
        let mut detail = [0u8; 128];
        let r = ffi::t262_refusal(tag, name.as_bytes(), &mut code, &mut detail).unwrap();
        assert_eq!(
            &code[..(r >> 32) as usize],
            want.code.as_bytes(),
            "{tag}: {name:?}"
        );
        assert_eq!(
            &detail[..r as u32 as usize],
            want.message.as_bytes(),
            "{tag}: {name:?}"
        );
    }
    let mut realm = Realm::new(Limits::default(), SessionInputs::default());
    check(5, "", realm.snapshot().unwrap_err());
    if let Err(Failure::Refused(r)) = realm.load(Vec::new()) {
        check(2, "", r)
    } else {
        panic!()
    }
    if let Err(Failure::Refused(r)) = realm.detach(BufferHandle(0)) {
        check(4, "", r)
    } else {
        panic!()
    }
    let mut seed = 0x262u64;
    let pieces = [
        "run", "printed", "\0", "\n", "é", "💡", "Run", "\x01", "\t", "print", " ", "", "ed",
    ];
    for i in 0..limit {
        let mut name = String::new();
        for _ in 0..i % 9 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            name.push_str(pieces[(seed >> 32) as usize % pieces.len()]);
        }
        let tag = ffi::t262_export(name.as_bytes()).unwrap();
        match realm.start_call(&name, &[], &[], &Shape::Unit, &mut NoHost) {
            CallOutcome::Settled(Err(Failure::Refused(r))) => {
                assert!(tag == 0 || tag == 1, "{name:?}");
                check(tag, &name, r)
            }
            CallOutcome::Settled(Ok(Value::InlineStr(_))) => assert_eq!(tag, 2, "{name:?}"),
            x => panic!("{name:?} {x:?}"),
        }
    }
}

// Crossing the Oxc boundary. Feed the original a complete program. K
// receives only the identifier and scope observation for that program.
fn profile_case(i: usize) {
    use exact_js_test262::{meta::Meta, run::refused_call};
    let global = i % 3 != 0;
    let id = match i % 4 {
        0 => "eval",
        1 => "Function",
        2 => "unlisted",
        _ => "capability",
    };
    let names = ["eval", "Function", "capability", "eval"];
    let source = if global {
        format!("/*{i}*/ {id}()")
    } else {
        format!("function f{i}({id}) {{ {id}() }}")
    };
    let expected = refused_call(&Meta::default(), &source, &names);
    let j = ffi::t262_reference(
        global,
        id.as_bytes(),
        b"evalFunctioncapabilityeval",
        &[4, 12, 22, 26],
    )
    .unwrap();
    assert_eq!(names.get(j as usize).copied(), expected, "{source}");
}

fn profile_vectors() {
    use exact_js_test262::{ibex3::Ibex3, meta::Meta, run::refused_call, Engine};
    let names = Ibex3.profile().refused_calls;
    for (i, (id, global)) in [
        ("eval", true),
        ("eval", false),
        ("Function", true),
        ("noop", true),
    ]
    .into_iter()
    .enumerate()
    {
        let program = if global {
            format!("{id}()")
        } else {
            format!("function local({id}){{{id}()}}")
        };
        let found = refused_call(&Meta::default(), &program, names);
        let want = names
            .iter()
            .position(|&name| Some(name) == found)
            .unwrap_or(names.len());
        println!("pub fn test_realm_global_{i}() -> bool:\n\tvar ends: FixedArray[u32,2]=fixed_new()\n\tends[0]={}\n\tends[1]={}\n\treturn t262_reference(global:{global},name:{},data:{},ends:ends.as_slice())=={want}",names[0].len(),names.concat().len(),bytes(id),bytes(&names.concat()));
    }
}
