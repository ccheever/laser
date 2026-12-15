// The original executable writes one ordered answer stream. The adapted
// executable consumes it, comparing each answer before taking another step.
// Each binary links its own Plan observation decoder and evaluator.
use std::io::{BufRead, BufReader, BufWriter, Write};

fn wait_plans() -> Vec<Plan> {
    [
        "component App:\n  state z = 2\n  state a = 1\n  derive total = z + a\n  derive test = total == total\n  derive chain = test\n  view:\n    text total.toString()\n",
        "component App:\n  state x = 1\n  mutation saved as shape string\n  derive busy = pending(saved)\n  derive failedSave = failed(saved)\n  derive chain = busy\n  derive test = x == 1\n  view:\n    text test.toString()\n",
        include_str!(concat!(env!("OUT_DIR"),"/fixture1")),
        include_str!(concat!(env!("OUT_DIR"),"/fixture0")),
    ].iter().map(|s|contract::compile(s).unwrap()).collect()
}

fn generated_waits(control: bool, trials: usize) {
    let path = Path::new(env!("OUT_DIR")).join("rust.answers");
    let mut dst = control.then(|| BufWriter::new(std::fs::File::create(&path).unwrap()));
    let mut src = (!control).then(|| BufReader::new(std::fs::File::open(&path).unwrap()));
    let mut line = String::new();
    let mut seed = 0x5eed_u64;
    let mut draw = |bound: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((seed >> 32) as usize) % bound
    };
    let plans = wait_plans();
    let images: Vec<_> = plans.iter().map(|p| p.encode()).collect();
    let long = "é".repeat(150);
    let names = [
        "total",
        "test",
        "chain",
        "ready",
        "north",
        "busy",
        "failedSave",
        "",
        "tes",
        "te\0st",
        "tést",
        "x",
        "rows",
        &long,
    ];
    let slots = [
        "z", "a", "x", "rows", "choice", "unknown", "z", "a", "", "π",
    ];
    let values = [
        "0",
        "-0.0",
        "1",
        "2",
        " 3 ",
        "1e308",
        "1e400",
        "\"1\"",
        "NaN",
        "[]",
        "[[[1,2]]]",
        "[[[1,2,3]]]",
        "[\"north\"]",
        "[\"west\"]",
        "null",
        "true",
        "",
        "\u{1}",
        "\n2\t",
    ];
    let defaults = [
        ("test", "z", "1"),
        ("test", "x", "1"),
        ("ready", "rows", "[[[1,2]]]"),
        ("north", "choice", "[\"north\"]"),
    ];
    let mut counts = [[0usize; 2]; 3];
    let mut damaged = 0;
    for i in 0..trials {
        let which = draw(plans.len());
        let plan = &plans[which];
        let mut bytes = images[which].clone();
        let mut damage = None;
        if draw(50) == 0 {
            let at = draw(bytes.len());
            bytes[at] ^= 1 + draw(255) as u8;
            damage = Some((at, bytes[at]));
            damaged += 1;
        }
        let (root, key, v) = defaults[which];
        let mut roots: Vec<String> = (0..draw(5))
            .map(|_| names[draw(names.len())].into())
            .collect();
        let mut paths: Vec<String> = (0..draw(7))
            .map(|_| slots[draw(slots.len())].into())
            .collect();
        let mut answer: Vec<String> = (0..paths.len())
            .map(|_| values[draw(values.len())].into())
            .collect();
        // Keep enough fully valid inputs to compare evaluations as well as refusals.
        if i % 5 == 0 {
            roots = strings(&[root]);
            paths = strings(&[key]);
            answer = strings(&[v]);
            if which == 0 {
                roots.push("total".into());
                paths.push("a".into());
                answer.push((draw(1000) as i32 - 500).to_string());
            }
        }
        if draw(20) == 0 {
            answer.push("null".into());
        }
        let needle = if i % 2 == 0 {
            plan.str(plan.derives[draw(plan.derives.len())].name)
        } else {
            names[draw(names.len())]
        };
        let lookup = observed::lookup(plan, needle);
        let found = observed::paths(&bytes, &roots);
        let read = observed::observed(&bytes, &roots, &paths, &answer);
        for (pair, success) in
            counts
                .iter_mut()
                .zip([lookup.is_some(), found.is_ok(), read.is_ok()])
        {
            pair[success as usize] += 1;
        }
        let record = format!("{lookup:?}\t{found:?}\t{read:?}\n");
        if let Some(out) = dst.as_mut() {
            out.write_all(record.as_bytes()).unwrap();
        }
        if let Some(input) = src.as_mut() {
            line.clear();
            input.read_line(&mut line).unwrap();
            assert_eq!(line,record,"trial {i} plan {which} damage {damage:?} lookup {needle:?} roots {roots:?} paths {paths:?} values {answer:?}");
        }
    }
    if let Some(out) = dst.as_mut() {
        out.flush().unwrap();
    }
    if let Some(input) = src.as_mut() {
        assert!(input.fill_buf().unwrap().is_empty());
    }
    let mut report = serde_json::Map::new();
    for (name, [rejected, accepted]) in ["derive", "paths", "observed"].into_iter().zip(counts) {
        assert!(accepted > 0 && rejected > 0);
        report.insert(
            name.into(),
            json!({"trials":accepted+rejected,"accepted":accepted,"refused":rejected}),
        );
    }
    report.insert("damaged_inputs".into(), json!(damaged));
    println!("{}", serde_json::Value::Object(report));
}
