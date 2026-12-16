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
